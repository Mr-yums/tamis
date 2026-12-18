//! Famille « coffre » : secrets du client (clé Bright Data, mot de passe d'application Gmail),
//! stockés CHIFFRÉS. Le service ne voit jamais la forme chiffrée, l'adaptateur jamais l'interface.

use async_trait::async_trait;

use super::depot::ErreurDepot;
use crate::secret::Secret;

/// Lecture d'un secret.
#[derive(Debug, Clone)]
pub enum LectureSecret {
    /// Aucun secret de ce nom.
    Absent,
    /// Secret déchiffré.
    Present(Secret),
    /// Secret présent mais indéchiffrable (clé de chiffrement remplacée ou fichier abîmé).
    Illisible,
}

/// Coffre chiffré.
#[async_trait]
pub trait Coffre: Send + Sync {
    /// Chiffre et range un secret (remplace l'ancien).
    async fn ecrire(&self, nom: &str, valeur: &Secret) -> Result<(), ErreurDepot>;
    /// Lit et déchiffre un secret.
    async fn lire(&self, nom: &str) -> Result<LectureSecret, ErreurDepot>;
    /// Supprime un secret (sans erreur s'il n'existe pas).
    async fn effacer(&self, nom: &str) -> Result<(), ErreurDepot>;
}
