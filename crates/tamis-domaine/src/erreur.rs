//! Erreurs du domaine : messages en français, jamais de valeur fournie.

/// Erreur métier : une donnée ne respecte pas une règle du domaine.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErreurDomaine {
    /// Le texte de l'offre est vide : on refuse de la trier « à l'aveugle ».
    #[error("offre sans texte : le champ de description n'a pas été lu")]
    TexteVide,
    /// Un champ obligatoire manque.
    #[error("champ obligatoire manquant : {0}")]
    ChampManquant(&'static str),
    /// Colonne inconnue du tableau.
    #[error("colonne inconnue")]
    ColonneInconnue,
    /// Statut d'exigence inconnu.
    #[error("statut d'exigence inconnu (attendu : ok, partiel, manque, a_verifier)")]
    StatutInconnu,
    /// Nature d'exigence inconnue.
    #[error("nature d'exigence inconnue (attendu : competence, experience, diplome, langue, modalite)")]
    NatureInconnue,
    /// Une appréciation doit contenir au moins une exigence.
    #[error("appréciation vide : au moins une exigence est nécessaire")]
    AppreciationVide,
    /// Trop d'exigences (garde-fou contre un agent bavard).
    #[error("trop d'exigences (maximum {0})")]
    TropDExigences(usize),
    /// Recherche de collecte invalide (message lisible).
    #[error("{0}")]
    RechercheInvalide(String),
}
