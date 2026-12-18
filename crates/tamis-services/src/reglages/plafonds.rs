//! Plafonds de collecte : offres par collecte, crédits gratuits par mois, et ce que l'agent IA peut
//! lancer seul. Par défaut l'agent ne lance AUCUNE collecte réelle sans l'accord de l'humain.

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::Reglages;
use crate::acteur::Acteur;
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::{compter, Nom};

const PLAFONDS: &str = "collecte.plafonds";

/// Plafonds de collecte.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Plafonds {
    /// Nombre d'offres maximum par collecte.
    pub offres: u32,
    /// Ancien plafond en dollars d'une collecte d'agent (sources payantes). Conservé pour les
    /// réglages déjà enregistrés ; les sources actuelles se comptent en crédits.
    #[serde(default)]
    pub agent_usd: f64,
    /// Crédits gratuits Bright Data que Tamis peut consommer par mois (pool partagé de 5 000).
    #[serde(default = "credits_par_defaut")]
    pub credits_mois: u32,
    /// L'agent peut lancer une collecte réelle sans confirmation de l'humain (toujours sous le
    /// plafond mensuel de crédits). Non par défaut.
    #[serde(default)]
    pub agent_sans_confirmation: bool,
}

/// Plafond prudent : un cinquième de l'offre gratuite, le reste du pool restant libre pour tes autres usages.
fn credits_par_defaut() -> u32 {
    1000
}

impl Default for Plafonds {
    fn default() -> Self {
        Self {
            offres: 100,
            agent_usd: 0.0,
            credits_mois: credits_par_defaut(),
            agent_sans_confirmation: false,
        }
    }
}

impl Reglages {
    /// Plafonds de collecte.
    ///
    /// Illisibles : les valeurs prudentes par défaut s'appliquent (agent sans droit), et c'est journalisé.
    pub async fn plafonds(&self) -> Resultat<Plafonds> {
        Ok(match self.depot.valeur(PLAFONDS).await? {
            None => Plafonds::default(),
            Some(v) => serde_json::from_value(v).unwrap_or_else(|_| {
                tracing::warn!("plafonds de collecte illisibles : valeurs prudentes par défaut");
                Plafonds::default()
            }),
        })
    }

    /// Change les plafonds de collecte (humain seulement : l'appel HTTP le garantit).
    pub async fn changer_plafonds(&self, plafonds: Plafonds, acteur: &Acteur) -> Resultat<Plafonds> {
        if !(1..=1000).contains(&plafonds.offres) {
            return Err(ErreurService::Refus("plafond d'offres entre 1 et 1 000".into()));
        }
        if !(0.0..=100.0).contains(&plafonds.agent_usd) || plafonds.agent_usd.is_nan() {
            return Err(ErreurService::Refus("plafond de l'agent entre 0 et 100 $".into()));
        }
        if plafonds.credits_mois > 100_000 {
            return Err(ErreurService::Refus(
                "plafond de crédits entre 0 et 100 000 par mois".into(),
            ));
        }
        self.depot.ecrire_valeur(PLAFONDS, &json!(plafonds)).await?;
        let agent = if plafonds.agent_sans_confirmation {
            "l'agent peut collecter sans te demander"
        } else {
            "l'agent te demande avant toute collecte réelle"
        };
        let action = format!(
            "réglé {{tes}} plafonds de collecte : {} au plus, {} par mois, {agent}",
            compter(u64::from(plafonds.offres), Nom::f("offre", "offres")),
            compter(
                u64::from(plafonds.credits_mois),
                Nom::m("crédit gratuit", "crédits gratuits")
            )
        );
        self.noter(acteur, &action).await?;
        Ok(plafonds)
    }
}
