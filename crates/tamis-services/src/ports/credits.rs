//! Famille « budget de crédits » : chaque requête ou enregistrement livré par Bright Data consomme un
//! crédit d'un pool mensuel PARTAGÉ (5 000 crédits publiés). Le dépassement n'est pas bloqué par le
//! fournisseur : Tamis réserve les crédits AVANT l'appel et refuse au-delà de son plafond local.

use async_trait::async_trait;

/// Compteur de crédits du mois en cours.
#[async_trait]
pub trait BudgetCredits: Send + Sync {
    /// Réserve `n` crédits pour une requête sur le point de partir ; refus lisible si le plafond
    /// mensuel serait dépassé (rien n'est alors réservé).
    async fn reserver(&self, n: u64) -> Result<(), String>;
    /// Corrige une réservation une fois le nombre réellement livré connu : rend les crédits non
    /// consommés, ou ajoute (sans refus, c'est déjà dépensé) ceux livrés au-delà.
    async fn corriger(&self, reserves: u64, consommes: u64) -> Result<(), String>;
    /// Crédits utilisés par Tamis ce mois-ci et plafond mensuel.
    async fn etat(&self) -> Result<(u64, u64), String>;
}
