//! Famille « boîte mail » : dépôt d'un brouillon dans le dossier
//! Brouillons. Volontairement, AUCUNE méthode d'envoi n'existe dans ce trait.

use async_trait::async_trait;

/// Erreur de boîte : message lisible, sans secret.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ErreurBoite(pub String);

/// Message à déposer en brouillon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageBrouillon {
    /// Destinataire (vide : le candidat le complètera dans sa messagerie).
    pub destinataire: Option<String>,
    /// Objet.
    pub objet: String,
    /// Corps (la lettre).
    pub corps: String,
    /// Pièce jointe texte : (nom de fichier, contenu) — le CV adapté.
    pub piece_jointe: Option<(String, String)>,
}

/// Résultat d'un dépôt réussi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepotEffectue {
    /// Dossier où le brouillon a été déposé.
    pub dossier: String,
}

/// Une boîte mail capable de recevoir des brouillons.
#[async_trait]
pub trait Boite: Send + Sync {
    /// Description lisible (ex. « Gmail · prenom@gmail.com » ou « non configurée »).
    fn description(&self) -> String;

    /// Vrai si la boîte est une vraie messagerie (et pas une boîte de démonstration).
    fn reelle(&self) -> bool;

    /// Dépose le message dans le dossier Brouillons. Ne l'envoie jamais.
    async fn deposer_brouillon(&self, message: &MessageBrouillon) -> Result<DepotEffectue, ErreurBoite>;
}
