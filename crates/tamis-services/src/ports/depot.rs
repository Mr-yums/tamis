//! Famille « stockage » : un trait par agrégat, réunis par le
//! super-trait `Depot` (héritage d'interface).

use async_trait::async_trait;
use serde_json::Value;
use tamis_domaine::{Brouillon, Criteres, Offre, Profil, VersionCv};

use crate::acteur::Evenement;
use crate::collecte::RapportCollecte;

/// Erreur de stockage : message lisible, sans contenu utilisateur.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ErreurDepot(pub String);

/// Offres suivies.
#[async_trait]
pub trait DepotOffres: Send + Sync {
    /// Une offre par identifiant.
    async fn offre(&self, id: &str) -> Result<Option<Offre>, ErreurDepot>;
    /// Toutes les offres, les plus récentes d'abord.
    async fn offres(&self) -> Result<Vec<Offre>, ErreurDepot>;
    /// Crée ou remplace une offre.
    async fn enregistrer_offre(&self, offre: &Offre) -> Result<(), ErreurDepot>;
}

/// Profil du candidat et critères de recherche.
#[async_trait]
pub trait DepotProfil: Send + Sync {
    /// Profil courant, s'il a été importé.
    async fn profil(&self) -> Result<Option<Profil>, ErreurDepot>;
    /// Remplace le profil.
    async fn enregistrer_profil(&self, profil: &Profil) -> Result<(), ErreurDepot>;
    /// Critères courants (valeurs par défaut si jamais enregistrés).
    async fn criteres(&self) -> Result<Criteres, ErreurDepot>;
    /// Remplace les critères.
    async fn enregistrer_criteres(&self, criteres: &Criteres) -> Result<(), ErreurDepot>;
    /// Versions importées du CV de base, de la plus ancienne à la plus récente.
    async fn versions_cv(&self) -> Result<Vec<VersionCv>, ErreurDepot>;
    /// Ajoute une version du CV de base.
    async fn ajouter_version_cv(&self, version: &VersionCv) -> Result<(), ErreurDepot>;
}

/// Réglages non secrets (adresse Gmail, plafonds, recherches enregistrées…), en JSON.
#[async_trait]
pub trait DepotReglages: Send + Sync {
    /// Valeur d'un réglage.
    async fn valeur(&self, cle: &str) -> Result<Option<Value>, ErreurDepot>;
    /// Écrit un réglage.
    async fn ecrire_valeur(&self, cle: &str, valeur: &Value) -> Result<(), ErreurDepot>;
    /// Efface un réglage.
    async fn effacer_valeur(&self, cle: &str) -> Result<(), ErreurDepot>;
}

/// Brouillons de candidature.
#[async_trait]
pub trait DepotBrouillons: Send + Sync {
    /// Brouillon d'une offre.
    async fn brouillon(&self, offre_id: &str) -> Result<Option<Brouillon>, ErreurDepot>;
    /// Crée ou remplace le brouillon d'une offre.
    async fn enregistrer_brouillon(&self, brouillon: &Brouillon) -> Result<(), ErreurDepot>;
    /// Tous les brouillons.
    async fn brouillons(&self) -> Result<Vec<Brouillon>, ErreurDepot>;
    /// Supprime le brouillon d'une offre.
    async fn supprimer_brouillon(&self, offre_id: &str) -> Result<(), ErreurDepot>;
}

/// Historique des collectes.
#[async_trait]
pub trait DepotCollectes: Send + Sync {
    /// Ajoute un rapport de collecte.
    async fn enregistrer_collecte(&self, rapport: &RapportCollecte) -> Result<(), ErreurDepot>;
    /// Tous les rapports, du plus récent au plus ancien.
    async fn collectes(&self) -> Result<Vec<RapportCollecte>, ErreurDepot>;
}

/// Journal d'activité.
#[async_trait]
pub trait Journal: Send + Sync {
    /// Ajoute une ligne.
    async fn noter(&self, evenement: &Evenement) -> Result<(), ErreurDepot>;
    /// Dernières lignes, de la plus récente à la plus ancienne.
    async fn journal(&self, limite: usize) -> Result<Vec<Evenement>, ErreurDepot>;
}

/// Stockage complet de Tamis.
pub trait Depot:
    DepotOffres + DepotProfil + DepotBrouillons + DepotCollectes + DepotReglages + Journal
{
}

impl<T> Depot for T where
    T: DepotOffres + DepotProfil + DepotBrouillons + DepotCollectes + DepotReglages + Journal
{
}

impl From<ErreurDepot> for crate::erreur::ErreurService {
    fn from(e: ErreurDepot) -> Self {
        crate::erreur::ErreurService::Stockage(e.0)
    }
}
