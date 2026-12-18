//! Coffre chiffré : ChaCha20-Poly1305 (bibliothèque `ring`), nonce aléatoire par écriture, nom du
//! secret lié en données associées (un chiffré ne peut pas être déplacé sous un autre nom).
//! La clé de chiffrement est générée au premier démarrage dans un fichier en 600 du volume de
//! données : elle reste sur la machine du client, à côté de la base. Quiconque copie le volume entier
//! copie aussi la clé ; le chiffrement protège surtout d'une fuite de la base seule.

use std::io::Write;
use std::path::Path;

use async_trait::async_trait;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305, NONCE_LEN};
use ring::rand::{SecureRandom, SystemRandom};
use rusqlite::{params, OptionalExtension};
use tamis_services::ports::{Coffre, ErreurDepot, LectureSecret};
use tamis_services::secret::Secret;

use crate::stockage::{erreur_sqlite, SqliteDepot};

/// Taille de la clé (octets).
const TAILLE_CLE: usize = 32;

/// Coffre chiffré rangé dans la base SQLite (table `secrets`).
#[derive(Clone)]
pub struct CoffreChiffre {
    depot: SqliteDepot,
    cle: std::sync::Arc<LessSafeKey>,
    alea: SystemRandom,
}

fn erreur(texte: &str) -> ErreurDepot {
    ErreurDepot(format!("coffre : {texte}"))
}

fn hex(octets: &[u8]) -> String {
    octets.iter().map(|o| format!("{o:02x}")).collect()
}

fn depuis_hex(texte: &str) -> Option<Vec<u8>> {
    let t = texte.trim();
    if !t.len().is_multiple_of(2) {
        return None;
    }
    (0..t.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(t.get(i..i + 2)?, 16).ok())
        .collect()
}

/// Lit la clé du fichier, ou la crée (600) si elle n'existe pas. Un lien symbolique est refusé.
pub fn charger_ou_creer_cle(chemin: &Path) -> Result<[u8; TAILLE_CLE], ErreurDepot> {
    match std::fs::symlink_metadata(chemin) {
        Ok(m) if m.file_type().is_symlink() => {
            Err(erreur("le fichier de clé est un lien symbolique : refusé"))
        }
        Ok(_) => {
            restreindre(chemin);
            let texte = std::fs::read_to_string(chemin).map_err(|_| erreur("fichier de clé illisible"))?;
            depuis_hex(&texte)
                .and_then(|v| <[u8; TAILLE_CLE]>::try_from(v).ok())
                .ok_or_else(|| erreur("fichier de clé abîmé"))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let mut cle = [0u8; TAILLE_CLE];
            SystemRandom::new()
                .fill(&mut cle)
                .map_err(|_| erreur("générateur aléatoire indisponible"))?;
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut f = options
                .open(chemin)
                .map_err(|_| erreur("création du fichier de clé impossible"))?;
            f.write_all(format!("{}\n", hex(&cle)).as_bytes())
                .and_then(|()| f.sync_all())
                .map_err(|_| erreur("écriture du fichier de clé impossible"))?;
            tracing::info!("clé de chiffrement des secrets créée");
            Ok(cle)
        }
        Err(_) => Err(erreur("fichier de clé inaccessible")),
    }
}

/// Déménage la clé d'un ancien emplacement (dans le volume des données) vers son emplacement
/// séparé, une seule fois : copie en 600, relecture, puis effacement de l'ancienne. Renvoie vrai si
/// la clé a été déménagée. Ne remplace jamais une clé déjà présente à la nouvelle place.
pub fn demenager_cle(ancien: &Path, nouveau: &Path) -> Result<bool, ErreurDepot> {
    if ancien == nouveau || nouveau.exists() || !ancien.is_file() {
        return Ok(false);
    }
    let cle = charger_ou_creer_cle(ancien)?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut f = options
        .open(nouveau)
        .map_err(|_| erreur("déménagement de la clé impossible (nouvel emplacement)"))?;
    f.write_all(format!("{}\n", hex(&cle)).as_bytes())
        .and_then(|()| f.sync_all())
        .map_err(|_| erreur("écriture de la clé déménagée impossible"))?;
    if charger_ou_creer_cle(nouveau)? != cle {
        return Err(erreur("clé déménagée illisible : l'ancienne est conservée"));
    }
    std::fs::remove_file(ancien).map_err(|_| erreur("ancienne clé non effacée"))?;
    tracing::info!("clé de chiffrement déplacée hors du volume des données");
    Ok(true)
}

#[cfg(unix)]
fn restreindre(chemin: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Err(e) = std::fs::set_permissions(chemin, std::fs::Permissions::from_mode(0o600)) {
        tracing::warn!("droits du fichier de clé non restreints : {e}");
    }
}

#[cfg(not(unix))]
fn restreindre(_chemin: &Path) {}

impl CoffreChiffre {
    /// Coffre avec une clé brute (tests) ou chargée par `charger_ou_creer_cle`.
    pub fn new(depot: SqliteDepot, cle: &[u8; TAILLE_CLE]) -> Result<Self, ErreurDepot> {
        let cle = UnboundKey::new(&CHACHA20_POLY1305, cle).map_err(|_| erreur("clé invalide"))?;
        Ok(Self {
            depot,
            cle: std::sync::Arc::new(LessSafeKey::new(cle)),
            alea: SystemRandom::new(),
        })
    }

    /// Ouvre le coffre avec le fichier de clé du volume de données.
    pub fn ouvrir(depot: SqliteDepot, fichier_cle: &Path) -> Result<Self, ErreurDepot> {
        Self::new(depot, &charger_ou_creer_cle(fichier_cle)?)
    }

    fn chiffrer(&self, nom: &str, valeur: &Secret) -> Result<(Vec<u8>, Vec<u8>), ErreurDepot> {
        let mut nonce = [0u8; NONCE_LEN];
        self.alea
            .fill(&mut nonce)
            .map_err(|_| erreur("générateur aléatoire indisponible"))?;
        let mut tampon = valeur.exposer().as_bytes().to_vec();
        self.cle
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(nom.as_bytes()),
                &mut tampon,
            )
            .map_err(|_| erreur("chiffrement impossible"))?;
        Ok((nonce.to_vec(), tampon))
    }

    fn dechiffrer(&self, nom: &str, nonce: &[u8], mut chiffre: Vec<u8>) -> Option<Secret> {
        let nonce = Nonce::try_assume_unique_for_key(nonce).ok()?;
        let clair = self
            .cle
            .open_in_place(nonce, Aad::from(nom.as_bytes()), &mut chiffre)
            .ok()?;
        std::str::from_utf8(clair).ok().map(Secret::new)
    }
}

#[async_trait]
impl Coffre for CoffreChiffre {
    async fn ecrire(&self, nom: &str, valeur: &Secret) -> Result<(), ErreurDepot> {
        let (nonce, chiffre) = self.chiffrer(nom, valeur)?;
        let nom = nom.to_string();
        self.depot
            .avec(move |c| {
                c.execute(
                    "INSERT INTO secrets (nom, nonce, chiffre) VALUES (?1, ?2, ?3)
                     ON CONFLICT(nom) DO UPDATE SET nonce = excluded.nonce, chiffre = excluded.chiffre",
                    params![nom, nonce, chiffre],
                )
                .map_err(|e| erreur_sqlite(&e))?;
                Ok(())
            })
            .await
    }

    async fn lire(&self, nom: &str) -> Result<LectureSecret, ErreurDepot> {
        let n = nom.to_string();
        let ligne: Option<(Vec<u8>, Vec<u8>)> = self
            .depot
            .avec(move |c| {
                c.query_row(
                    "SELECT nonce, chiffre FROM secrets WHERE nom = ?1",
                    params![n],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(|e| erreur_sqlite(&e))
            })
            .await?;
        Ok(match ligne {
            None => LectureSecret::Absent,
            Some((nonce, chiffre)) => match self.dechiffrer(nom, &nonce, chiffre) {
                Some(s) => LectureSecret::Present(s),
                None => {
                    tracing::warn!("un secret enregistré est indéchiffrable (clé remplacée ?) : à ressaisir");
                    LectureSecret::Illisible
                }
            },
        })
    }

    async fn effacer(&self, nom: &str) -> Result<(), ErreurDepot> {
        let nom = nom.to_string();
        self.depot
            .avec(move |c| {
                c.execute("DELETE FROM secrets WHERE nom = ?1", params![nom])
                    .map_err(|e| erreur_sqlite(&e))?;
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_aller_retour() {
        let o = [0u8, 15, 255, 16];
        assert_eq!(depuis_hex(&hex(&o)), Some(o.to_vec()));
        assert_eq!(depuis_hex("abc"), None);
    }

    /// GARDE — ne pas supprimer : protège le chiffrement des secrets. Voir AGENTS.md.
    #[tokio::test]
    async fn garde_chiffrement_aller_retour_et_mauvaise_cle() {
        let depot = SqliteDepot::en_memoire().expect("base");
        let coffre = CoffreChiffre::new(depot.clone(), &[7u8; 32]).expect("coffre");
        coffre
            .ecrire("x", &Secret::new("valeur-secrete-123"))
            .await
            .expect("écrit");
        let lu = coffre.lire("x").await.expect("lu");
        assert!(matches!(&lu, LectureSecret::Present(s) if s.exposer() == "valeur-secrete-123"));
        let autre = CoffreChiffre::new(depot, &[8u8; 32]).expect("coffre");
        assert!(matches!(
            autre.lire("x").await.expect("lu"),
            LectureSecret::Illisible
        ));
        coffre.effacer("x").await.expect("effacé");
        assert!(matches!(
            coffre.lire("x").await.expect("lu"),
            LectureSecret::Absent
        ));
    }

    #[test]
    fn cle_demenagee_une_seule_fois_sans_perte() {
        let d = tempfile::tempdir().expect("dossier");
        let (ancien, nouveau) = (d.path().join("donnees-cle"), d.path().join("cle-separee"));
        let cle = charger_ou_creer_cle(&ancien).expect("créée");
        assert!(demenager_cle(&ancien, &nouveau).expect("déménagée"));
        assert!(!ancien.exists());
        assert_eq!(charger_ou_creer_cle(&nouveau).expect("relue"), cle);
        // Une seconde fois : rien à faire ; une clé déjà en place n'est jamais remplacée.
        assert!(!demenager_cle(&ancien, &nouveau).expect("rien"));
        let _ = charger_ou_creer_cle(&ancien).expect("autre clé");
        assert!(!demenager_cle(&ancien, &nouveau).expect("rien"));
        assert_eq!(charger_ou_creer_cle(&nouveau).expect("relue"), cle);
    }
}
