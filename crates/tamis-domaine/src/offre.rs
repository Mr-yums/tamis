//! L'offre d'emploi et la colonne du tableau où se trouve sa carte.

use serde::{Deserialize, Serialize};

use crate::appreciation::Appreciation;
use crate::criteres::Prefiltre;
use crate::erreur::ErreurDomaine;
use crate::exigence::Exigence;

/// Colonne du tableau (kanban). « Écartées » est le bac des offres mises de côté.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Colonne {
    /// Nouvelle offre, pas encore triée.
    ALire,
    /// Offre retenue (par l'agent ou par l'humain).
    Gardees,
    /// Un brouillon (CV adapté + lettre) est prêt.
    BrouillonPret,
    /// L'humain a envoyé sa candidature lui-même.
    Envoyee,
    /// Offre écartée (pré-filtre, agent ou humain).
    Ecartees,
}

impl Colonne {
    /// Toutes les colonnes, dans l'ordre d'affichage.
    pub const TOUTES: [Colonne; 5] = [
        Colonne::ALire,
        Colonne::Gardees,
        Colonne::BrouillonPret,
        Colonne::Envoyee,
        Colonne::Ecartees,
    ];

    /// Identifiant stable (base de données, API).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Colonne::ALire => "a_lire",
            Colonne::Gardees => "gardees",
            Colonne::BrouillonPret => "brouillon_pret",
            Colonne::Envoyee => "envoyee",
            Colonne::Ecartees => "ecartees",
        }
    }

    /// Lit un identifiant de colonne.
    pub fn depuis_code(code: &str) -> Result<Self, ErreurDomaine> {
        Colonne::TOUTES
            .into_iter()
            .find(|c| c.code() == code)
            .ok_or(ErreurDomaine::ColonneInconnue)
    }

    /// Seul l'humain peut marquer une candidature comme envoyée : l'agent n'envoie jamais rien.
    #[must_use]
    pub fn reservee_a_l_humain(self) -> bool {
        matches!(self, Colonne::Envoyee)
    }
}

/// Offre telle que livrée par une source, avant tout traitement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OffreBrute {
    /// Identifiant stable chez la source (ex. `job_posting_id`).
    pub id_source: String,
    /// Nom de la source (ex. « glassdoor »).
    pub source: String,
    /// Intitulé du poste.
    pub titre: String,
    /// Entreprise.
    pub entreprise: String,
    /// Lieu.
    pub lieu: String,
    /// Texte complet de l'offre. Vide = champ non lu : l'offre sera refusée, jamais triée.
    pub texte: String,
    /// Lien vers l'offre.
    pub url: String,
    /// Lien de candidature direct, s'il existe.
    pub lien_candidature: Option<String>,
    /// Fourchette de salaire lisible, si fournie.
    pub salaire: Option<String>,
}

impl OffreBrute {
    /// Vérifie qu'une offre est exploitable : un texte non vide et un intitulé.
    pub fn valider(&self) -> Result<(), ErreurDomaine> {
        if self.titre.trim().is_empty() {
            return Err(ErreurDomaine::ChampManquant("intitulé"));
        }
        if self.texte.trim().is_empty() {
            return Err(ErreurDomaine::TexteVide);
        }
        Ok(())
    }

    /// Identifiant interne : source + identifiant de la source.
    #[must_use]
    pub fn id(&self) -> String {
        format!("{}-{}", self.source, self.id_source)
    }
}

/// Offre suivie par Tamis, avec son état de tri.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Offre {
    /// Identifiant interne.
    pub id: String,
    /// Données de la source.
    #[serde(flatten)]
    pub brute: OffreBrute,
    /// Date (AAAA-MM-JJ) à laquelle Tamis l'a vue pour la première fois.
    pub premiere_vue: String,
    /// Colonne actuelle.
    pub colonne: Colonne,
    /// Résultat du pré-filtre déterministe.
    pub prefiltre: Prefiltre,
    /// Exigences extraites par règles (sans IA), confrontées au CV.
    pub extraction: Vec<Exigence>,
    /// Appréciation de l'agent IA, vérifiée par la porte, si elle existe.
    pub appreciation: Option<Appreciation>,
    /// Un brouillon existe pour cette offre.
    pub a_brouillon: bool,
    /// La carte a été déplacée à la main : le tri automatique ne la bouge plus.
    #[serde(default)]
    pub deplacee_par_humain: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colonnes_aller_retour() {
        for c in Colonne::TOUTES {
            assert_eq!(Colonne::depuis_code(c.code()), Ok(c));
        }
        assert!(Colonne::depuis_code("inconnue").is_err());
    }

    #[test]
    fn texte_vide_refuse() {
        let o = OffreBrute {
            id_source: "1".into(),
            source: "glassdoor".into(),
            titre: "Data".into(),
            entreprise: "X".into(),
            lieu: "Lyon".into(),
            texte: "  ".into(),
            url: String::new(),
            lien_candidature: None,
            salaire: None,
        };
        assert_eq!(o.valider(), Err(ErreurDomaine::TexteVide));
    }
}
