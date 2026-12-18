//! Mode de recherche : un emploi (salarié) ou des missions en freelance. Le mode oriente la collecte
//! (mots de la requête, sites visés) et, plus tard, la rédaction (lettre de motivation ou message de
//! prise de contact). Emploi par défaut.

use serde::{Deserialize, Serialize};

/// Ce que l'utilisateur cherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Un emploi : CDI, CDD… (défaut).
    #[default]
    Emploi,
    /// Des missions en indépendant (freelance, portage).
    Freelance,
}

impl Mode {
    /// Les deux modes, dans l'ordre d'affichage.
    pub const TOUS: [Mode; 2] = [Mode::Emploi, Mode::Freelance];

    /// Libellé lisible.
    #[must_use]
    pub fn libelle(self) -> &'static str {
        match self {
            Mode::Emploi => "Emploi",
            Mode::Freelance => "Freelance",
        }
    }

    /// Mots ajoutés à la requête d'un moteur de recherche (sans opérateur).
    #[must_use]
    pub fn mots_web(self) -> &'static str {
        match self {
            Mode::Emploi => "offre d'emploi",
            Mode::Freelance => "mission freelance",
        }
    }

    /// Mot ajouté aux mots-clés envoyés à un jeu de données (LinkedIn, Indeed, Glassdoor), qui n'a pas
    /// de filtre « type de contrat » utilisable.
    #[must_use]
    pub fn mot_jeu(self) -> Option<&'static str> {
        match self {
            Mode::Emploi => None,
            Mode::Freelance => Some("freelance"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Mode;

    #[test]
    fn emploi_par_defaut_et_serde() {
        assert_eq!(Mode::default(), Mode::Emploi);
        let m: Mode = serde_json::from_str("\"freelance\"").expect("lisible");
        assert_eq!(m, Mode::Freelance);
        assert_eq!(Mode::Emploi.mots_web(), "offre d'emploi");
        assert_eq!(Mode::Freelance.mot_jeu(), Some("freelance"));
    }
}
