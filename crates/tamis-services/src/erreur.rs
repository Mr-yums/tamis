//! Erreurs des services. Aucun secret ni contenu utilisateur dans les
//! messages : seulement la nature du problème.

use tamis_domaine::ErreurDomaine;

/// Erreur d'un cas d'usage.
#[derive(Debug, thiserror::Error)]
pub enum ErreurService {
    /// Règle métier non respectée.
    #[error(transparent)]
    Domaine(#[from] ErreurDomaine),
    /// Problème de stockage.
    #[error("problème de stockage : {0}")]
    Stockage(String),
    /// La source d'offres a échoué ou n'a rien livré d'exploitable.
    #[error("la collecte a échoué : {0}")]
    Source(String),
    /// La boîte mail a refusé le dépôt.
    #[error("{0}")]
    Boite(String),
    /// Élément introuvable.
    #[error("{0} introuvable")]
    Introuvable(String),
    /// Appel payant : l'humain doit confirmer le coût estimé avant le lancement.
    #[error("confirmation requise : {0}")]
    ConfirmationRequise(String),
    /// Action refusée par une règle de sécurité (ex. l'agent ne marque jamais « envoyée »).
    #[error("{0}")]
    Refus(String),
}

/// Raccourci de résultat des services.
pub type Resultat<T> = Result<T, ErreurService>;
