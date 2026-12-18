//! Famille « connecteurs » : fabrique des sources et boîtes à partir des réglages du moment, et tests
//! de connexion GRATUITS (aucune collecte, aucun dépôt). Les réglages pouvant changer à chaud, rien
//! n'est figé au démarrage.

use std::sync::Arc;

use async_trait::async_trait;
use serde::Serialize;

use super::{Boite, BudgetCredits, ReleveBrightData, SourceOffres};
use crate::secret::Secret;
use crate::sources::JeuBrightData;

/// Résultat d'un test de connexion (message lisible, jamais de secret).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Verification {
    /// Le test a réussi.
    pub reussie: bool,
    /// Ce qui a été vérifié (« format seulement », « LOGIN puis LOGOUT IMAP »…).
    pub portee: String,
    /// Message pour l'utilisateur.
    pub message: String,
}

/// Fabrique des adaptateurs.
#[async_trait]
pub trait Connecteurs: Send + Sync {
    /// Source de démonstration (snapshot rejoué, gratuit).
    fn demo(&self) -> Arc<dyn SourceOffres>;
    /// Source « jeu de données » Bright Data (LinkedIn, Indeed, Glassdoor) avec la clé du client et
    /// l'identifiant réglé ; 1 crédit par enregistrement livré, réservé avant le déclenchement.
    fn jeu(
        &self,
        cle: Secret,
        jeu: JeuBrightData,
        id_jeu: &str,
        budget: Arc<dyn BudgetCredits>,
    ) -> Arc<dyn SourceOffres>;
    /// Source « recherche web » (offre gratuite Bright Data : recherche puis lecture des annonces),
    /// bornée par le budget de crédits du mois.
    fn recherche_web(&self, cle: Secret, zone: &str, budget: Arc<dyn BudgetCredits>)
        -> Arc<dyn SourceOffres>;
    /// Boîte Gmail (IMAP) du client.
    fn gmail(&self, adresse: &str, mot_de_passe: Secret) -> Arc<dyn Boite>;
    /// Boîte imposée par l'environnement (démonstration), prioritaire si présente.
    fn boite_imposee(&self) -> Option<Arc<dyn Boite>>;
    /// Description du serveur IMAP utilisé (« imap.gmail.com:993 (TLS) »).
    fn serveur_imap(&self) -> String;
    /// Test GRATUIT de la clé Bright Data (et présence de la zone utilisée par la recherche web).
    async fn tester_brightdata(&self, cle: &Secret, zone: &str) -> Verification;
    /// Relevé réel de la consommation du mois (lecture seule, gratuite) : zone `zone` du `du` inclus au
    /// `au` EXCLU (dates AAAA-MM-JJ), et crédits gratuits du compte.
    async fn consommation(&self, cle: &Secret, zone: &str, du: &str, au: &str) -> ReleveBrightData;
    /// Test Gmail : LOGIN puis LOGOUT, rien n'est déposé.
    async fn tester_gmail(&self, adresse: &str, mot_de_passe: &Secret) -> Verification;
}
