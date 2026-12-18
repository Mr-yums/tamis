//! Pré-filtre déterministe, sans IA : intitulé visé, mots exclus, lieux.
//! Il écarte vite ce qui est hors cible ; le candidat peut toujours repêcher une carte à la main.

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::offre::OffreBrute;
use crate::texte::plier;

/// Critères de recherche du candidat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Criteres {
    /// L'intitulé doit contenir au moins un de ces mots (mot entier, sans accents ni casse).
    pub mots_titre: Vec<String>,
    /// Aucun de ces mots ne doit figurer dans l'intitulé.
    pub mots_exclus: Vec<String>,
    /// Lieux acceptés (vide = partout).
    pub lieux: Vec<String>,
    /// Ce que l'utilisateur cherche : emploi (défaut) ou missions freelance.
    #[serde(default)]
    pub mode: crate::mode::Mode,
}

impl Default for Criteres {
    fn default() -> Self {
        let v = |l: &[&str]| l.iter().map(|s| (*s).to_string()).collect();
        Self {
            mots_titre: v(&[
                "data",
                "python",
                "développeur",
                "développeuse",
                "logiciel",
                "intelligence artificielle",
                "IA",
                "machine learning",
                "backend",
            ]),
            mots_exclus: v(&["stage", "alternance", "alternant"]),
            lieux: Vec::new(),
            mode: crate::mode::Mode::Emploi,
        }
    }
}

/// Résultat du pré-filtre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Prefiltre {
    /// L'offre passe le pré-filtre.
    pub passe: bool,
    /// Mots de l'intitulé qui ont fait passer l'offre.
    pub mots_trouves: Vec<String>,
    /// Raisons d'écart, lisibles.
    pub raisons: Vec<String>,
}

/// Le mot (plié) apparaît-il comme mot entier dans le texte plié ?
pub(crate) fn contient_mot(texte_plie: &str, mot: &str) -> bool {
    let mot = plier(mot);
    if mot.is_empty() {
        return false;
    }
    Regex::new(&format!(
        r"(?:^|[^\p{{L}}\p{{N}}]){}(?:$|[^\p{{L}}\p{{N}}])",
        regex::escape(&mot)
    ))
    .is_ok_and(|r| r.is_match(texte_plie))
}

impl Criteres {
    /// Applique le pré-filtre à une offre.
    #[must_use]
    pub fn prefiltrer(&self, offre: &OffreBrute) -> Prefiltre {
        let titre = plier(&offre.titre);
        let mut raisons = Vec::new();
        let mots_trouves: Vec<String> = self
            .mots_titre
            .iter()
            .filter(|m| contient_mot(&titre, m))
            .cloned()
            .collect();
        if !self.mots_titre.is_empty() && mots_trouves.is_empty() {
            raisons.push("Intitulé hors cible (aucun mot-clé visé)".to_string());
        }
        for exclu in self.mots_exclus.iter().filter(|m| contient_mot(&titre, m)) {
            raisons.push(format!("Mot exclu dans l'intitulé : {exclu}"));
        }
        // Page web lue sans l'annonce (seules les pages lues sur le web : les jeux de données livrent
        // un vrai texte d'offre).
        if offre.source == "web" && crate::page::page_illisible(&offre.titre, &offre.texte) {
            raisons.push(crate::page::RAISON_ILLISIBLE.to_string());
        }
        if crate::annonce::annonce_close(&offre.texte).is_some() {
            raisons.push("Annonce marquée pourvue ou expirée".to_string());
        }
        // Lieu inconnu (annonce lue sur le web sans champ lieu) : jamais « hors zone » par défaut.
        let lieu = plier(&offre.lieu);
        if !self.lieux.is_empty() && !lieu.is_empty() && !self.lieux.iter().any(|l| contient_mot(&lieu, l)) {
            raisons.push(format!("Lieu hors zone : {}", offre.lieu));
        }
        Prefiltre {
            passe: raisons.is_empty(),
            mots_trouves,
            raisons,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offre(titre: &str, lieu: &str) -> OffreBrute {
        OffreBrute {
            id_source: "1".into(),
            source: "test".into(),
            titre: titre.into(),
            entreprise: "X".into(),
            lieu: lieu.into(),
            texte: "texte".into(),
            url: String::new(),
            lien_candidature: None,
            salaire: None,
        }
    }

    #[test]
    fn intitule_vise_passe() {
        let c = Criteres::default();
        assert!(c.prefiltrer(&offre("Ingénieur DATA F/H", "Lyon")).passe);
        assert!(
            c.prefiltrer(&offre("Ingénieur en Intelligence artificielle (H/F)", "Lyon"))
                .passe
        );
        assert!(c.prefiltrer(&offre("Développeur C++ H/F", "Lyon")).passe);
    }

    #[test]
    fn hors_cible_ecarte() {
        let c = Criteres::default();
        let p = c.prefiltrer(&offre("Ingénieur Agression Source Froide H/F", "Lyon"));
        assert!(!p.passe);
        assert!(!c.prefiltrer(&offre("Stage - Ingénieur R&D data", "Lyon")).passe);
    }

    #[test]
    fn mot_entier_seulement() {
        let c = Criteres::default();
        // « ia » ne doit pas être trouvé dans « spécialiste ».
        assert!(!c.prefiltrer(&offre("Spécialiste réseau", "Lyon")).passe);
    }

    #[test]
    fn annonce_pourvue_ecartee() {
        let mut o = offre("Développeur Python", "Lyon");
        o.texte = "Mise à jour : poste déjà pourvu, merci.".into();
        let p = Criteres::default().prefiltrer(&o);
        assert!(!p.passe);
        assert!(p.raisons[0].contains("pourvue"));
    }

    #[test]
    fn page_web_illisible_ecartee() {
        let mut o = offre("Développeur Python (IA addict)", "");
        o.source = "web".into();
        o.texte = "Recherche emploi | Apec ## Vous avez déjà un compte ? Se connecter".into();
        let p = Criteres::default().prefiltrer(&o);
        assert!(!p.passe);
        assert!(p.raisons[0].starts_with("Page illisible"));
        o.source = "glassdoor".into();
        assert!(Criteres::default().prefiltrer(&o).passe, "seules les pages web");
    }

    #[test]
    fn lieu_filtre() {
        let c = Criteres {
            lieux: vec!["Lyon".into()],
            ..Criteres::default()
        };
        assert!(!c.prefiltrer(&offre("Data Engineer", "Paris")).passe);
        assert!(
            c.prefiltrer(&offre("Data Engineer", "")).passe,
            "lieu inconnu ≠ hors zone"
        );
    }
}
