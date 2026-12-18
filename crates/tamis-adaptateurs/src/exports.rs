//! Dossier des exports sur disque : le CV en PDF y est écrit pour que l'IA du candidat le joigne à un
//! brouillon par référence de fichier (`sha256:<empreinte>:<chemin>`).
//!
//! Un export = `<racine>/<offre>/<nom>`. Les exports plus vieux que la durée de vie sont supprimés à
//! chaque nouvel export (seulement dans la racine, sans suivre les liens). En Docker, la racine est un
//! dossier monté depuis la machine hôte : `chemin_hote` est alors le chemin rendu à l'IA, qui tourne
//! sur l'hôte et ne voit pas le chemin du conteneur.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};
use tamis_services::ports::{ErreurExport, Exports, FichierExporte};

/// Durée de vie par défaut d'un export : 24 heures.
pub const DUREE_DE_VIE: Duration = Duration::from_secs(24 * 3600);

/// Exports dans un dossier local.
#[derive(Debug, Clone)]
pub struct DossierExports {
    racine: PathBuf,
    chemin_hote: Option<PathBuf>,
    duree_de_vie: Duration,
}

/// Empreinte SHA-256 en 64 caractères hexadécimaux minuscules.
#[must_use]
pub fn sha256_hex(octets: &[u8]) -> String {
    Sha256::digest(octets).iter().map(|o| format!("{o:02x}")).collect()
}

fn nom_sur(nom: &str) -> bool {
    !nom.is_empty() && nom != "." && nom != ".." && !nom.contains(['/', '\\', '\0'])
}

/// Le dossier d'une offre prend les droits de la racine. En Docker, le conteneur écrit sous son propre
/// compte : sans cela, le candidat ne pourrait pas supprimer ses CV exportés depuis la machine hôte
/// (la racine montée est rendue inscriptible par tous, cf. docker-compose.yml).
fn copier_droits(racine: &Path, dossier: &Path) {
    let Ok(meta) = fs::metadata(racine) else { return };
    if fs::set_permissions(dossier, meta.permissions()).is_err() {
        tracing::warn!("droits du dossier d'export non copiés : {}", dossier.display());
    }
}

fn erreur(quoi: &str, e: &std::io::Error) -> ErreurExport {
    ErreurExport(format!("export du CV impossible ({quoi}) : {}", e.kind()))
}

impl DossierExports {
    /// Dossier `racine` (créé au premier export). `chemin_hote` : chemin de la même racine vu par l'IA
    /// (Docker), sinon le chemin absolu de `racine`.
    #[must_use]
    pub fn new(racine: PathBuf, chemin_hote: Option<PathBuf>) -> Self {
        Self { racine, chemin_hote, duree_de_vie: DUREE_DE_VIE }
    }

    /// Change la durée de vie des exports (tests).
    #[must_use]
    pub fn avec_duree_de_vie(mut self, duree: Duration) -> Self {
        self.duree_de_vie = duree;
        self
    }

    fn racine_absolue(&self) -> Result<PathBuf, ErreurExport> {
        fs::create_dir_all(&self.racine).map_err(|e| erreur("création du dossier", &e))?;
        fs::canonicalize(&self.racine).map_err(|e| erreur("chemin du dossier", &e))
    }

    /// Supprime les entrées de la racine plus vieilles que la durée de vie. Renvoie leur nombre.
    pub fn nettoyer(&self) -> usize {
        let Ok(entrees) = fs::read_dir(&self.racine) else { return 0 };
        let limite = SystemTime::now().checked_sub(self.duree_de_vie);
        let mut n = 0;
        for entree in entrees.flatten() {
            let Ok(meta) = fs::symlink_metadata(entree.path()) else { continue };
            let vieux = match (meta.modified(), limite) {
                (Ok(date), Some(limite)) => date <= limite,
                _ => false,
            };
            if !vieux {
                continue;
            }
            let fait = if meta.is_dir() {
                fs::remove_dir_all(entree.path())
            } else {
                fs::remove_file(entree.path())
            };
            if fait.is_ok() {
                n += 1;
            } else {
                tracing::warn!("export ancien non supprimé : {}", entree.path().display());
            }
        }
        n
    }

    fn chemin_vu(&self, racine: &Path, relatif: &Path) -> String {
        self.chemin_hote
            .as_deref()
            .unwrap_or(racine)
            .join(relatif)
            .to_string_lossy()
            .into_owned()
    }
}

impl Exports for DossierExports {
    fn ecrire(&self, sous_dossier: &str, nom: &str, octets: &[u8]) -> Result<FichierExporte, ErreurExport> {
        if !nom_sur(sous_dossier) || !nom_sur(nom) {
            return Err(ErreurExport("nom de fichier d'export non sûr".into()));
        }
        let supprimes = self.nettoyer();
        if supprimes > 0 {
            tracing::info!("exports anciens supprimés : {supprimes}");
        }
        let racine = self.racine_absolue()?;
        let dossier = racine.join(sous_dossier);
        fs::create_dir_all(&dossier).map_err(|e| erreur("création du dossier de l'offre", &e))?;
        copier_droits(&racine, &dossier);
        let provisoire = dossier.join(format!(".{nom}.part"));
        fs::write(&provisoire, octets).map_err(|e| erreur("écriture", &e))?;
        fs::rename(&provisoire, dossier.join(nom)).map_err(|e| erreur("écriture", &e))?;
        Ok(FichierExporte {
            chemin: self.chemin_vu(&racine, &Path::new(sous_dossier).join(nom)),
            sha256: sha256_hex(octets),
            taille_octets: octets.len() as u64,
        })
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn racine_neuve(nom: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("tamis-exports-{nom}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&r);
        fs::create_dir_all(&r).expect("racine");
        r
    }

    fn mode(p: &Path) -> u32 {
        fs::metadata(p).expect("meta").permissions().mode() & 0o777
    }

    /// GARDE — ne pas supprimer : protège la suppression des CV exportés depuis l'hôte (Docker). Voir AGENTS.md.
    #[test]
    fn garde_dossier_de_l_offre_prend_les_droits_de_la_racine() {
        // Cas Docker : racine montée en 777, le candidat doit pouvoir supprimer ses CV depuis l'hôte.
        let r = racine_neuve("777");
        fs::set_permissions(&r, fs::Permissions::from_mode(0o777)).expect("chmod");
        DossierExports::new(r.clone(), None).ecrire("offre-1", "CV.pdf", b"%PDF").expect("export");
        assert_eq!(mode(&r.join("offre-1")), 0o777);

        // Hors Docker : racine privée, le dossier de l'offre reste privé.
        let r2 = racine_neuve("700");
        fs::set_permissions(&r2, fs::Permissions::from_mode(0o700)).expect("chmod");
        DossierExports::new(r2.clone(), None).ecrire("offre-1", "CV.pdf", b"%PDF").expect("export");
        assert_eq!(mode(&r2.join("offre-1")), 0o700);
        let _ = fs::remove_dir_all(&r);
        let _ = fs::remove_dir_all(&r2);
    }
}
