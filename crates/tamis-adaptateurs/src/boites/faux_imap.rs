//! Faux serveur IMAP, en clair, pour les tests et la recette : il
//! accepte LOGIN, LIST, APPEND et LOGOUT, et garde les messages reçus en mémoire. Ce n'est PAS Gmail.

use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// Dossier annoncé avec l'attribut `\Drafts` (nom localisé comme chez Gmail en français).
pub const DOSSIER: &str = "[Gmail]/Brouillons";

/// Messages reçus : (dossier, message).
pub type Recus = Arc<Mutex<Vec<(String, String)>>>;

/// Faux serveur IMAP.
pub struct FauxImap {
    adresse: String,
    mot_de_passe: String,
    recus: Recus,
}

fn ranger(recus: &Recus, dossier: String, message: String) {
    if let Ok(mut v) = recus.lock() {
        v.push((dossier, message));
    }
}

impl FauxImap {
    /// Crée un serveur qui n'accepte que ces identifiants.
    #[must_use]
    pub fn new(adresse: &str, mot_de_passe: &str) -> Self {
        Self {
            adresse: adresse.into(),
            mot_de_passe: mot_de_passe.into(),
            recus: Recus::default(),
        }
    }

    /// Accès aux messages reçus.
    #[must_use]
    pub fn recus(&self) -> Recus {
        self.recus.clone()
    }

    /// Sert les connexions jusqu'à l'arrêt du processus.
    pub async fn servir(self, ecouteur: TcpListener) {
        let attendu = format!("LOGIN \"{}\" \"{}\"", self.adresse, self.mot_de_passe);
        while let Ok((flux, _)) = ecouteur.accept().await {
            let (recus, attendu) = (self.recus.clone(), attendu.clone());
            tokio::spawn(async move {
                if let Err(e) = session(flux, &attendu, &recus).await {
                    tracing::debug!("faux IMAP : session close ({e})");
                }
            });
        }
    }
}

async fn session(flux: TcpStream, attendu: &str, recus: &Recus) -> std::io::Result<()> {
    let (lecture, mut ecriture) = flux.into_split();
    let mut lecture = BufReader::new(lecture);
    ecriture.write_all(b"* OK faux IMAP pret\r\n").await?;
    let mut connecte = false;
    loop {
        let mut ligne = String::new();
        if lecture.read_line(&mut ligne).await? == 0 {
            return Ok(());
        }
        let ligne = ligne.trim_end();
        let (etiquette, commande) = ligne.split_once(' ').unwrap_or((ligne, ""));
        let reponse = if commande.starts_with("LOGIN") {
            connecte = commande == attendu;
            if connecte {
                format!("{etiquette} OK LOGIN\r\n")
            } else {
                format!("{etiquette} NO [AUTHENTICATIONFAILED] identifiants invalides\r\n")
            }
        } else if !connecte {
            format!("{etiquette} NO non connecte\r\n")
        } else if commande.starts_with("LIST") {
            format!("* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n* LIST (\\Drafts \\HasNoChildren) \"/\" \"{DOSSIER}\"\r\n{etiquette} OK LIST\r\n")
        } else if let Some(reste) = commande.strip_prefix("APPEND ") {
            let dossier = reste.split('"').nth(1).unwrap_or_default().to_string();
            let taille: usize = reste
                .rsplit('{')
                .next()
                .and_then(|t| t.trim_end_matches('}').parse().ok())
                .unwrap_or(0);
            ecriture.write_all(b"+ pret\r\n").await?;
            let mut message = vec![0u8; taille];
            lecture.read_exact(&mut message).await?;
            let mut fin = String::new();
            lecture.read_line(&mut fin).await?;
            tracing::info!("faux IMAP : brouillon reçu dans « {dossier} » ({taille} octets)");
            ranger(recus, dossier, String::from_utf8_lossy(&message).into_owned());
            format!("{etiquette} OK [APPENDUID 1 1] APPEND\r\n")
        } else if commande.starts_with("LOGOUT") {
            ecriture
                .write_all(format!("* BYE\r\n{etiquette} OK LOGOUT\r\n").as_bytes())
                .await?;
            return Ok(());
        } else {
            format!("{etiquette} BAD commande inconnue\r\n")
        };
        ecriture.write_all(reponse.as_bytes()).await?;
    }
}
