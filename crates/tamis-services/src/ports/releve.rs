//! Relevé RÉEL de la consommation chez Bright Data (lecture seule, API de gestion du compte) :
//! - `GET /zone/cost` : usage de la zone de la recherche web sur une période (borne de fin EXCLUSIVE) ;
//! - `GET /trials/free_tier` : crédits gratuits inclus, utilisés et restants du compte.
//!
//! Une valeur que Bright Data ne communique pas reste `None` (« inconnu ») : jamais 0 par défaut.

use serde::{Deserialize, Serialize};

/// Issue d'une lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatutLecture {
    /// Lue.
    Ok,
    /// Aucune clé (ou aucune zone) : rien n'a été demandé.
    NonConnecte,
    /// Clé refusée ou sans le droit nécessaire.
    Refuse,
    /// Réseau, délai, format inattendu.
    Indisponible,
}

/// Usage d'une zone sur la période.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageZone {
    /// Issue.
    pub statut: StatutLecture,
    /// Zone lue.
    pub zone: String,
    /// Requêtes comptées par Bright Data (champ `custom.reqs_serp`), si présentes.
    pub requetes: Option<u64>,
    /// Coût facturé en dollars (champ `cost`), si présent.
    pub cout_usd: Option<f64>,
    /// Explication lisible quand la lecture n'a pas abouti.
    pub message: Option<String>,
}

/// Crédits gratuits du compte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OffreGratuite {
    /// Issue.
    pub statut: StatutLecture,
    /// Offre gratuite active sur le compte.
    pub active: Option<bool>,
    /// Crédits inclus ce mois.
    pub incluses: Option<u64>,
    /// Crédits utilisés ce mois (tous usages du compte).
    pub utilisees: Option<u64>,
    /// Crédits restants ce mois.
    pub restantes: Option<u64>,
    /// Explication lisible quand la lecture n'a pas abouti.
    pub message: Option<String>,
}

/// Relevé complet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleveBrightData {
    /// Usage de la zone de la recherche web.
    pub zone: UsageZone,
    /// Crédits gratuits du compte.
    pub offre_gratuite: OffreGratuite,
}

impl ReleveBrightData {
    /// Relevé « rien demandé » (pas de clé).
    #[must_use]
    pub fn non_connecte(zone: &str, message: &str) -> Self {
        Self {
            zone: UsageZone {
                statut: StatutLecture::NonConnecte,
                zone: zone.to_string(),
                requetes: None,
                cout_usd: None,
                message: Some(message.to_string()),
            },
            offre_gratuite: OffreGratuite {
                statut: StatutLecture::NonConnecte,
                active: None,
                incluses: None,
                utilisees: None,
                restantes: None,
                message: Some(message.to_string()),
            },
        }
    }

    /// Les deux lectures ont abouti.
    #[must_use]
    pub fn complet(&self) -> bool {
        self.zone.statut == StatutLecture::Ok && self.offre_gratuite.statut == StatutLecture::Ok
    }
}
