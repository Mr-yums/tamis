//! Refus de la clé par Bright Data (401 / 403), traité au même endroit pour toutes les routes :
//! test de la clé, recherche web, jeux de données, relevé de consommation.
//!
//! - 401 avec « Token expired » → clé expirée (Bright Data fixe une date d'expiration à la création) ;
//! - 401 autre → clé invalide ;
//! - 403 → clé sans les droits nécessaires (permission de la clé).
//!
//! Le motif renvoyé par Bright Data est affiché, court, sur une ligne, et jamais avec la clé.

use serde_json::Value;

use crate::secret::Secret;

const MOTIF_MAX: usize = 120;
const OU_CREER: &str = "Account settings › API keys";

/// Nature du refus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenreRefus {
    Expiree,
    Invalide,
    SansDroit,
}

/// Refus classé, avec le motif court renvoyé par Bright Data (vide s'il n'y en a pas).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusCle {
    pub genre: GenreRefus,
    pub motif: String,
}

impl RefusCle {
    /// Classe une réponse ; `None` si le statut n'est ni 401 ni 403.
    #[must_use]
    pub fn classer(statut: u16, corps: &str, cle: &Secret) -> Option<Self> {
        let motif = motif(corps, cle);
        let genre = match statut {
            401 if motif.to_lowercase().contains("expired") => GenreRefus::Expiree,
            401 => GenreRefus::Invalide,
            403 => GenreRefus::SansDroit,
            _ => return None,
        };
        Some(Self { genre, motif })
    }

    /// Lit la réponse si c'est un refus (le corps est consommé), sinon la rend telle quelle.
    pub async fn depuis(reponse: reqwest::Response, cle: &Secret) -> Result<reqwest::Response, Self> {
        let statut = reponse.status().as_u16();
        if !matches!(statut, 401 | 403) {
            return Ok(reponse);
        }
        let corps = reponse.text().await.unwrap_or_default();
        Err(Self::classer(statut, &corps, cle).unwrap_or(Self {
            genre: GenreRefus::Invalide,
            motif: String::new(),
        }))
    }

    /// Phrase pour l'abonné : quoi faire, puis le motif de Bright Data.
    #[must_use]
    pub fn message(&self) -> String {
        let conseil = match self.genre {
            GenreRefus::Expiree => format!(
                "Clé expirée : crée une nouvelle clé dans Bright Data ({OU_CREER}) en choisissant une \
                 date d'expiration plus lointaine, puis colle-la dans Réglages."
            ),
            GenreRefus::Invalide => format!(
                "Clé invalide : Bright Data ne la reconnaît pas. Recopie-la depuis {OU_CREER} \
                 (ou crée-en une nouvelle)."
            ),
            GenreRefus::SansDroit => format!(
                "Clé sans les droits nécessaires : Bright Data refuse cette action pour cette clé. \
                 Vérifie sa permission dans {OU_CREER}."
            ),
        };
        self.avec_motif(conseil)
    }

    /// Ajoute « (Bright Data : « motif »)» à une phrase propre à l'appelant.
    #[must_use]
    pub fn avec_motif(&self, phrase: String) -> String {
        if self.motif.is_empty() {
            phrase
        } else {
            format!("{phrase} (Bright Data : « {} »)", self.motif)
        }
    }
}

/// Motif court : champ `error` / `message` d'un JSON, sinon le texte brut ; une ligne, sans la clé.
fn motif(corps: &str, cle: &Secret) -> String {
    let texte = serde_json::from_str::<Value>(corps)
        .ok()
        .and_then(|v| {
            ["error", "message", "reason"]
                .iter()
                .find_map(|c| v.get(*c).and_then(Value::as_str).map(str::to_string))
        })
        .unwrap_or_else(|| corps.to_string());
    let mut ligne: String = texte
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let secret = cle.exposer();
    if secret.len() >= 8 {
        ligne = ligne.replace(secret, "…");
    }
    if ligne.starts_with('<') {
        return String::new(); // page HTML : rien de lisible à montrer
    }
    if ligne.chars().count() > MOTIF_MAX {
        ligne = ligne.chars().take(MOTIF_MAX).collect::<String>() + "…";
    }
    ligne
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cle() -> Secret {
        Secret::new("cle-secrete-0123456789")
    }

    #[test]
    fn expiree_invalide_sans_droit() {
        let r = RefusCle::classer(401, "Token expired", &cle()).expect("refus");
        assert_eq!(r.genre, GenreRefus::Expiree);
        assert!(r.message().starts_with("Clé expirée"));
        assert!(r.message().contains("« Token expired »"));
        let r = RefusCle::classer(401, r#"{"error":"Invalid token"}"#, &cle()).expect("refus");
        assert_eq!(
            (r.genre, r.motif.as_str()),
            (GenreRefus::Invalide, "Invalid token")
        );
        let r = RefusCle::classer(403, "", &cle()).expect("refus");
        assert_eq!(r.genre, GenreRefus::SansDroit);
        assert!(!r.message().contains("Bright Data : «"));
        assert!(RefusCle::classer(500, "x", &cle()).is_none());
    }

    #[test]
    fn motif_court_sans_la_cle() {
        let corps = format!("bad key cle-secrete-0123456789\n{}", "x".repeat(300));
        let r = RefusCle::classer(401, &corps, &cle()).expect("refus");
        assert!(!r.motif.contains("0123456789"));
        assert!(!r.motif.contains('\n'));
        assert!(r.motif.chars().count() <= MOTIF_MAX + 1);
        let html = RefusCle::classer(401, "<html><body>401</body></html>", &cle()).expect("refus");
        assert!(html.motif.is_empty());
    }
}
