//! Données d'une collecte : choix de la source, demande, estimation, rapport.

use serde::{Deserialize, Serialize};
use tamis_domaine::Recherche;

use crate::formulation::FaitCollecte;

/// Source choisie pour une collecte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ChoixSource {
    /// Snapshot de démonstration, filtré localement (gratuit).
    #[default]
    Demo,
    /// Bright Data · Glassdoor avec la clé du client (jeu de données, payant).
    Brightdata,
    /// Recherche web avec l'offre gratuite Bright Data : recherche d'annonces puis lecture de chacune.
    Web,
    /// Bright Data · LinkedIn Jobs (jeu de données, 1 crédit par offre livrée).
    Linkedin,
    /// Bright Data · Indeed (jeu de données, 1 crédit par offre livrée).
    Indeed,
}

impl ChoixSource {
    /// Libellé court pour le journal (« démo », « recherche web », « Glassdoor »).
    #[must_use]
    pub fn court(self) -> &'static str {
        match self {
            Self::Demo => "démo",
            Self::Brightdata => "Bright Data · Glassdoor",
            Self::Web => "recherche web",
            Self::Linkedin => "Bright Data · LinkedIn Jobs",
            Self::Indeed => "Bright Data · Indeed",
        }
    }

    /// Code stable (clé du compteur de crédits par source).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Demo => "demo",
            Self::Brightdata => "glassdoor",
            Self::Web => "web",
            Self::Linkedin => "linkedin",
            Self::Indeed => "indeed",
        }
    }

    /// Jeu de données Bright Data correspondant (aucun pour la démo et la recherche web).
    #[must_use]
    pub fn jeu(self) -> Option<crate::sources::JeuBrightData> {
        use crate::sources::JeuBrightData;
        match self {
            Self::Brightdata => Some(JeuBrightData::Glassdoor),
            Self::Linkedin => Some(JeuBrightData::Linkedin),
            Self::Indeed => Some(JeuBrightData::Indeed),
            Self::Demo | Self::Web => None,
        }
    }

    /// Toutes les sources réelles (hors démo), dans l'ordre d'affichage.
    pub const REELLES: [ChoixSource; 4] = [Self::Web, Self::Linkedin, Self::Indeed, Self::Brightdata];
}

/// Demande de collecte.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DemandeCollecte {
    /// Critères ; `None` = tout le snapshot de démonstration.
    #[serde(default)]
    pub recherche: Option<Recherche>,
    /// Source (ancienne forme, une seule source) : utilisée si `sources` est vide.
    #[serde(default)]
    pub source: ChoixSource,
    /// Sources cochées pour cette collecte (lancées l'une après l'autre). Vide = `source`.
    #[serde(default)]
    pub sources: Vec<ChoixSource>,
    /// Confirmation explicite du coût estimé (obligatoire pour un appel payant).
    #[serde(default)]
    pub confirmer_cout: bool,
    /// Recherche enregistrée relancée, le cas échéant.
    #[serde(default)]
    pub recherche_id: Option<String>,
}

impl DemandeCollecte {
    /// Sources effectives, sans doublon ; la démo ne se combine pas avec une source réelle.
    #[must_use]
    pub fn sources_effectives(&self) -> Vec<ChoixSource> {
        let mut v: Vec<ChoixSource> = Vec::new();
        for s in if self.sources.is_empty() {
            std::slice::from_ref(&self.source)
        } else {
            self.sources.as_slice()
        } {
            if !v.contains(s) {
                v.push(*s);
            }
        }
        if v.len() > 1 {
            v.retain(|s| *s != ChoixSource::Demo);
        }
        v
    }
}

/// Ce qu'une source consommera au plus.
#[derive(Debug, Clone, Serialize)]
pub struct EstimationSource {
    /// Source.
    pub source: ChoixSource,
    /// Nom lisible.
    pub nom: String,
    /// Crédits au plus (absent : la source ne consomme pas de crédits).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits_max: Option<u64>,
    /// Détail lisible (« 2 recherches + 1 lecture par annonce », « 1 crédit par offre livrée »).
    pub detail: String,
}

/// Estimation affichée AVANT de lancer.
#[derive(Debug, Clone, Serialize)]
pub struct Estimation {
    /// Source (lisible).
    pub source: String,
    /// Appel payant.
    pub payante: bool,
    /// Offres visées.
    pub nombre: u32,
    /// Coût maximal estimé, en dollars (0 si gratuit).
    pub cout_estime_usd: f64,
    /// Phrase prête à afficher.
    pub phrase: String,
    /// Plafond d'un agent.
    pub plafond_agent_usd: f64,
    /// Crédits gratuits consommés au plus (recherche web), sinon absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits_max: Option<u64>,
    /// Crédits encore disponibles ce mois sous le plafond de Tamis (recherche web), sinon absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits_restants: Option<u64>,
    /// Détail par source.
    #[serde(default)]
    pub detail: Vec<EstimationSource>,
    /// Raison d'une confirmation obligatoire avant de lancer (dépassement possible des crédits
    /// gratuits), sinon absente.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a_confirmer: Option<String>,
}

/// Rapport d'une collecte, réussie ou non.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct RapportCollecte {
    /// Date et heure.
    pub date: String,
    /// Source (lisible).
    pub source: String,
    /// La source est payante (appel réel au fournisseur).
    pub payante: bool,
    /// Critères demandés (absents pour le snapshot complet).
    #[serde(default)]
    pub criteres: Option<Recherche>,
    /// Résumé lisible des critères.
    #[serde(default)]
    pub resume: String,
    /// Qui a lancé la collecte.
    #[serde(default)]
    pub lancee_par: String,
    /// Offres exploitables gardées.
    pub trouvees: u64,
    /// Offres jamais vues auparavant.
    pub nouvelles: u64,
    /// Offres refusées faute de texte (champ de description non lu ou vide).
    pub sans_texte: u64,
    /// Offres du snapshot qui ne correspondent pas à la recherche (démo, filtre local).
    #[serde(default)]
    pub hors_recherche: u64,
    /// Offres retirées APRÈS COUP par le filtre de contrat.
    #[serde(default)]
    pub ecartees_apres_coup: u64,
    /// Résultats de recherche qui n'étaient pas des annonces (listes, annuaires) : jamais des offres.
    #[serde(default)]
    pub hors_annonces: u64,
    /// Annonces closes (expirées, pourvues), signalées et non rangées.
    #[serde(default)]
    pub closes: u64,
    /// Offres gardées dont le lieu lu n'est pas le lieu recherché (signalées, lieu sur la carte).
    #[serde(default)]
    pub hors_lieu: u64,
    /// Crédits gratuits consommés.
    #[serde(default)]
    pub credits: u64,
    /// Crédits consommés par source (code de source → crédits).
    #[serde(default)]
    pub credits_par_source: std::collections::BTreeMap<String, u64>,
    /// Source choisie (absente dans l'historique ancien : déduite de `payante`).
    #[serde(default)]
    pub genre: Option<ChoixSource>,
    /// Toutes les sources lancées (plusieurs sources cochées), sinon vide.
    #[serde(default)]
    pub sources: Vec<ChoixSource>,
    /// Enregistrements livrés par le fournisseur.
    pub enregistrements: u64,
    /// Coût ESTIMÉ (enregistrements × tarif configuré), en dollars.
    pub cout_estime_usd: f64,
    /// Bilan en une phrase.
    #[serde(default)]
    pub bilan: String,
    /// Problèmes rencontrés, lisibles.
    pub erreurs: Vec<String>,
    /// Vrai si la source a répondu et livré au moins une offre lisible.
    pub reussie: bool,
}

/// Coût estimé d'une collecte, en dollars.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn estimer_cout(enregistrements: u64, tarif_pour_mille_usd: f64) -> f64 {
    enregistrements as f64 * tarif_pour_mille_usd / 1000.0
}

/// Montant lisible : 3 décimales sous 1 $ (0.075), 2 au-delà.
pub(super) fn montant(usd: f64) -> String {
    if usd < 1.0 {
        format!("{usd:.3}")
    } else {
        format!("{usd:.2}")
    }
}

pub(super) fn fait<'a>(r: &'a RapportCollecte, deja_a: Option<&'a str>) -> FaitCollecte<'a> {
    FaitCollecte {
        intitule: r.criteres.as_ref().map(Recherche::intitule).unwrap_or_default(),
        origine: if r.sources.len() > 1 {
            r.source.as_str()
        } else {
            r.genre
                .unwrap_or(if r.payante {
                    ChoixSource::Brightdata
                } else {
                    ChoixSource::Demo
                })
                .court()
        },
        livrees: r.enregistrements,
        hors_annonces: r.hors_annonces,
        closes: r.closes,
        hors_lieu: r.hors_lieu,
        retenues: r.trouvees,
        nouvelles: r.nouvelles,
        ecartees: r.hors_recherche + r.ecartees_apres_coup,
        deja_a,
        erreurs: if r.reussie { &[] } else { &r.erreurs },
    }
}
