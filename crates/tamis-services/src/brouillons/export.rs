//! CV en pièce jointe PAR RÉFÉRENCE de fichier : Tamis écrit le PDF dans le dossier des exports et rend
//! son chemin et son empreinte SHA-256. L'IA du candidat passe `sha256:<empreinte>:<chemin>` à son outil
//! de brouillon Gmail, qui lit le fichier lui-même : aucun contenu à recopier (une copie à la main du
//! base64 a déjà altéré un PDF, essai réel n° 10).

use std::sync::Arc;

use serde::Serialize;

use super::Brouillons;
use crate::erreur::{ErreurService, Resultat};
use crate::ports::{Exports, FichierExporte};

/// Le CV exporté, prêt à être joint par référence.
#[derive(Debug, Clone, Serialize)]
pub struct CvExporte {
    /// Nom du fichier à donner à la pièce jointe (`filename`).
    pub nom: String,
    /// Type MIME (`mimeType`).
    pub mime: &'static str,
    /// Fichier écrit : chemin absolu, SHA-256, taille.
    #[serde(flatten)]
    pub fichier: FichierExporte,
    /// Référence prête : `sha256:<64 hex minuscules>:<chemin absolu>`.
    pub reference: String,
}

/// Format de la référence de fichier attendue par l'outil de brouillon (`sha256:<hex>:<chemin>`).
#[must_use]
pub fn reference_fichier(f: &FichierExporte) -> String {
    format!("sha256:{}:{}", f.sha256, f.chemin)
}

/// Sous-dossier sûr pour une offre (lettres, chiffres, tirets).
fn sous_dossier(offre_id: &str) -> String {
    let propre: String = offre_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let propre = propre.trim_matches('-');
    if propre.is_empty() {
        "offre".into()
    } else {
        propre.chars().take(80).collect()
    }
}

/// Service d'export du CV adapté.
#[derive(Clone)]
pub struct ExportCv {
    brouillons: Brouillons,
    exports: Option<Arc<dyn Exports>>,
}

impl ExportCv {
    /// Service sans dossier d'exports (l'outil le dit clairement).
    #[must_use]
    pub fn new(brouillons: Brouillons, exports: Option<Arc<dyn Exports>>) -> Self {
        Self { brouillons, exports }
    }

    /// Écrit le CV adapté de l'offre (PDF, ou Markdown) dans le dossier des exports.
    ///
    /// # Errors
    /// Pas de dossier d'exports configuré, pas de CV dans le brouillon, écriture impossible.
    pub async fn exporter(&self, offre_id: &str, format: &str) -> Resultat<CvExporte> {
        let exports = self.exports.as_ref().ok_or_else(|| {
            ErreurService::Refus("aucun dossier d'exports n'est configuré (TAMIS_EXPORTS)".into())
        })?;
        let pj = self.brouillons.piece_jointe(offre_id, format).await?;
        let fichier = exports
            .ecrire(&sous_dossier(offre_id), &pj.nom, &pj.octets)
            .map_err(|e| ErreurService::Stockage(e.to_string()))?;
        Ok(CvExporte {
            reference: reference_fichier(&fichier),
            nom: pj.nom,
            mime: pj.mime,
            fichier,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sous_dossier_sur() {
        assert_eq!(sous_dossier("linkedin-4493788906"), "linkedin-4493788906");
        assert_eq!(sous_dossier("../../etc/x"), "etc-x");
        assert_eq!(sous_dossier("///"), "offre");
    }

    #[test]
    fn reference_au_format_attendu() {
        let f = FichierExporte { chemin: "/a/b/CV.pdf".into(), sha256: "ab".repeat(32), taille_octets: 3 };
        assert_eq!(reference_fichier(&f), format!("sha256:{}:/a/b/CV.pdf", "ab".repeat(32)));
    }
}
