//! Compteur affiché en haut de l'interface.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Chiffres de la collecte et du tableau.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Compteur {
    /// Offres connues (toutes collectes confondues).
    pub offres_trouvees: u64,
    /// Offres vues pour la première fois aujourd'hui.
    pub nouvelles_du_jour: u64,
    /// Coût cumulé ESTIMÉ des collectes PAYANTES, en dollars (tarif configuré × enregistrements).
    pub cout_estime_usd: f64,
    /// Rejeu d'un snapshot : coût estimé de la collecte d'origine (déjà payée, pas refacturée).
    pub cout_origine_rejeu_usd: Option<f64>,
    /// Tarif utilisé pour l'estimation ($ / 1 000 enregistrements).
    pub tarif_pour_mille_usd: f64,
    /// Date de la dernière collecte (RFC 3339).
    pub derniere_collecte: Option<String>,
    /// Source de la dernière collecte (lisible).
    pub derniere_source: Option<String>,
    /// Offres rejetées à la dernière collecte faute de texte lisible.
    pub sans_texte_derniere: u64,
    /// Nombre de cartes par colonne.
    pub par_colonne: BTreeMap<String, u64>,
    /// Offres appréciées par l'agent.
    pub appreciees: u64,
    /// Crédits gratuits (recherche web) consommés ce mois-ci par les collectes.
    #[serde(default)]
    pub credits_du_mois: u64,
    /// Au moins une collecte réelle (hors démo) a réussi : les offres ne sont plus seulement la démo.
    #[serde(default)]
    pub collecte_reelle: bool,
}
