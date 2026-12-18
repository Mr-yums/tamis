//! Famille « source d'offres » : jeu de données Bright Data, rejeu
//! d'un fichier, etc.

use async_trait::async_trait;
use tamis_domaine::{OffreBrute, Recherche};

/// Erreur d'une source : message lisible, sans secret.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ErreurSource(pub String);

/// Ce qu'une collecte a ramené.
#[derive(Debug, Clone, Default)]
pub struct LotCollecte {
    /// Offres lues (y compris celles dont le texte est vide : le service les refusera, visiblement).
    pub offres: Vec<OffreBrute>,
    /// Enregistrements facturables livrés par le fournisseur (base de l'estimation de coût).
    pub enregistrements: u64,
    /// Enregistrements illisibles (format inattendu), avec leur raison.
    pub illisibles: Vec<String>,
    /// Résultats de recherche qui n'étaient PAS des annonces (listes, annuaires, autres pages) :
    /// signalés, jamais comptés comme offres.
    pub hors_annonces: u64,
    /// Annonces lues mais closes (expirées, pourvues) : signalées, jamais rangées.
    pub closes: u64,
    /// Crédits consommés à l'offre gratuite (0 pour les autres sources).
    pub credits: u64,
    /// Collecte arrêtée en route APRÈS avoir consommé des crédits : la raison. Le lot reste rendu
    /// pour que les crédits dépensés soient comptés dans le rapport.
    pub interruption: Option<String>,
}

/// Une source d'offres d'emploi.
#[async_trait]
pub trait SourceOffres: Send + Sync {
    /// Nom lisible affiché dans l'interface (ex. « Bright Data · Glassdoor »).
    fn nom(&self) -> String;

    /// Vrai si la collecte coûte de l'argent au client (appel payant).
    fn payante(&self) -> bool;

    /// Vrai si la source applique elle-même mots-clés, lieu et nombre (appel au fournisseur) ; faux
    /// si elle rend tout son contenu et que le service filtre localement (snapshot de démonstration).
    fn filtre_a_la_source(&self) -> bool;

    /// Crédits gratuits consommés au plus par une collecte de `nombre` offres (`None` : la source
    /// ne consomme pas de crédits).
    fn credits_max(&self, _nombre: u32) -> Option<u64> {
        None
    }

    /// Lance une collecte. `None` = tout ce que la source sait rendre (démonstration seulement).
    async fn collecter(&self, recherche: Option<&Recherche>) -> Result<LotCollecte, ErreurSource>;
}
