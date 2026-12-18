//! Profil du candidat : son CV en texte (markdown ou texte brut).

use serde::{Deserialize, Serialize};

use crate::erreur::ErreurDomaine;
use crate::texte::plier;
use crate::vocabulaire::{competences_trouvees, Terme};

/// Le candidat, tel que son CV le décrit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profil {
    /// Nom affiché (première ligne du CV par défaut).
    pub nom: String,
    /// Texte intégral du CV : seule source admise pour les citations côté candidat.
    pub texte: String,
}

impl Profil {
    /// Construit un profil depuis le texte d'un CV ; le nom est la première ligne non vide.
    pub fn depuis_cv(texte: &str) -> Result<Self, ErreurDomaine> {
        let texte = texte.trim();
        if texte.is_empty() {
            return Err(ErreurDomaine::ChampManquant("texte du CV"));
        }
        let nom = texte
            .lines()
            .map(|l| l.trim().trim_start_matches('#').trim())
            .find(|l| !l.is_empty())
            .unwrap_or("Candidat")
            .to_string();
        Ok(Self {
            nom,
            texte: texte.to_string(),
        })
    }

    /// Compétences du vocabulaire présentes dans le CV.
    #[must_use]
    pub fn competences(&self) -> Vec<&'static Terme> {
        competences_trouvees(&plier(&self.texte))
    }

    /// Ligne du CV qui mentionne un terme (citation exacte, pour la preuve côté candidat).
    #[must_use]
    pub fn ligne_qui_mentionne(&self, terme: &Terme) -> Option<String> {
        self.texte
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .find(|l| terme.present_dans(&plier(l)))
            .map(|l| l.trim_start_matches(['-', '*', '#', ' ']).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nom_depuis_premiere_ligne() {
        let p = Profil::depuis_cv("# Camille Exemple\nDéveloppeuse Python").expect("CV valide");
        assert_eq!(p.nom, "Camille Exemple");
    }

    #[test]
    fn cv_vide_refuse() {
        assert!(Profil::depuis_cv("   ").is_err());
    }
}
