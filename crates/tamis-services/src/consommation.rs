//! Consommation Bright Data du mois : compteur LOCAL de Tamis (par source) à côté du relevé RÉEL du
//! compte (`GET /zone/cost` pour la zone de la recherche web, `GET /trials/free_tier` pour le reste des
//! 5 000 crédits gratuits). Le relevé est gardé 15 minutes en mémoire (1 minute s'il a échoué) pour ne
//! pas interroger Bright Data à chaque affichage. Repris de l'ancien relevé mensuel interne : période
//! du 1er du mois au 1er du mois suivant EXCLU, champ absent = inconnu.

use std::sync::{Arc, Mutex};

use chrono::{Datelike, NaiveDate, TimeZone};
use serde::Serialize;

use crate::credits::OFFRE_GRATUITE_PAR_MOIS;
use crate::erreur::{ErreurService, Resultat};
use crate::ports::{BudgetCredits, ReleveBrightData};
use crate::reglages::Reglages;

/// Durée de vie d'un relevé complet (secondes).
pub const CACHE_OK: i64 = 15 * 60;
/// Durée de vie d'un relevé incomplet (secondes) : on réessaie vite.
pub const CACHE_ECHEC: i64 = 60;

/// Bornes du mois de `jour` : 1er du mois (inclus) et 1er du mois suivant (EXCLU), AAAA-MM-JJ.
#[must_use]
pub fn bornes_du_mois(jour: NaiveDate) -> (String, String) {
    let debut = jour.with_day(1).unwrap_or(jour);
    let (annee, mois) = if debut.month() == 12 {
        (debut.year() + 1, 1)
    } else {
        (debut.year(), debut.month() + 1)
    };
    let fin = NaiveDate::from_ymd_opt(annee, mois, 1).unwrap_or(debut);
    (
        debut.format("%Y-%m-%d").to_string(),
        fin.format("%Y-%m-%d").to_string(),
    )
}

/// État affiché dans l'écran Réglages.
#[derive(Debug, Clone, Serialize)]
pub struct EtatConsommation {
    /// Premier jour de la période (inclus).
    pub du: String,
    /// Premier jour après la période (exclu).
    pub au_exclu: String,
    /// Crédits comptés par Tamis ce mois.
    pub tamis_utilises: u64,
    /// Plafond mensuel réglé dans Tamis.
    pub tamis_plafond: u64,
    /// Crédits comptés par Tamis, par source.
    pub tamis_par_source: std::collections::BTreeMap<String, u64>,
    /// Crédits gratuits publiés par mois.
    pub offre_publiee: u64,
    /// Relevé réel.
    pub reel: ReleveBrightData,
    /// Moment du relevé réel (RFC 3339).
    pub releve_le: String,
    /// Le relevé vient de la mémoire (moins de 15 minutes).
    pub depuis_cache: bool,
}

#[derive(Clone)]
struct Cache {
    empreinte: String,
    instant: i64,
    releve_le: String,
    releve: ReleveBrightData,
}

/// Horloge en secondes (injectable pour les tests).
pub type Horloge = Arc<dyn Fn() -> i64 + Send + Sync>;

/// Service de consommation.
#[derive(Clone)]
pub struct Consommation {
    reglages: Reglages,
    horloge: Horloge,
    cache: Arc<Mutex<Option<Cache>>>,
}

impl Consommation {
    /// Crée le service avec l'horloge système.
    #[must_use]
    pub fn new(reglages: Reglages) -> Self {
        Self::avec_horloge(reglages, Arc::new(|| chrono::Utc::now().timestamp()))
    }

    /// Crée le service avec une horloge donnée (tests).
    #[must_use]
    pub fn avec_horloge(reglages: Reglages, horloge: Horloge) -> Self {
        Self {
            reglages,
            horloge,
            cache: Arc::default(),
        }
    }

    /// Oublie le relevé gardé (clé ou zone changée, collecte terminée).
    pub fn invalider(&self) {
        if let Ok(mut c) = self.cache.lock() {
            *c = None;
        }
    }

    fn en_cache(&self, empreinte: &str, maintenant: i64) -> Option<Cache> {
        let c = self.cache.lock().ok()?.clone()?;
        let duree = if c.releve.complet() { CACHE_OK } else { CACHE_ECHEC };
        (c.empreinte == empreinte && maintenant - c.instant < duree).then_some(c)
    }

    /// Lit la consommation : compteur local + relevé réel (gardé 15 minutes).
    pub async fn lire(&self) -> Resultat<EtatConsommation> {
        let maintenant = (self.horloge)();
        let jour = chrono::Local
            .timestamp_opt(maintenant, 0)
            .single()
            .map_or_else(|| chrono::Local::now().date_naive(), |d| d.date_naive());
        let (du, au) = bornes_du_mois(jour);
        let zone = self.reglages.zone().await?;
        let cle = self.reglages.cle_brightdata().await?;
        let empreinte = format!(
            "{du}|{zone}|{}",
            cle.as_ref()
                .map(crate::secret::Secret::masque)
                .unwrap_or_default()
        );
        let (releve, releve_le, depuis_cache) = if let Some(c) = self.en_cache(&empreinte, maintenant) {
            (c.releve, c.releve_le, true)
        } else {
            let releve = match &cle {
                None => ReleveBrightData::non_connecte(
                    &zone,
                    "Ajoute ta clé Bright Data dans Réglages pour lire la consommation réelle.",
                ),
                Some(cle) => {
                    self.reglages
                        .connecteurs()
                        .consommation(cle, &zone, &du, &au)
                        .await
                }
            };
            let releve_le = crate::horloge::horodatage();
            if let Ok(mut c) = self.cache.lock() {
                *c = Some(Cache {
                    empreinte,
                    instant: maintenant,
                    releve_le: releve_le.clone(),
                    releve: releve.clone(),
                });
            }
            (releve, releve_le, false)
        };
        let credits = self.reglages.credits().await?;
        let (tamis_utilises, tamis_plafond) = credits.etat().await.map_err(ErreurService::Stockage)?;
        Ok(EtatConsommation {
            du,
            au_exclu: au,
            tamis_utilises,
            tamis_plafond,
            tamis_par_source: credits.par_source().await.map_err(ErreurService::Stockage)?,
            offre_publiee: OFFRE_GRATUITE_PAR_MOIS,
            reel: releve,
            releve_le,
            depuis_cache,
        })
    }

    /// Crédits gratuits restants selon Bright Data, si le relevé gardé en mémoire les connaît (aucun
    /// appel réseau ici).
    #[must_use]
    pub fn restants_connus(&self) -> Option<u64> {
        let c = self.cache.lock().ok()?.clone()?;
        c.releve.offre_gratuite.restantes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fin_de_mois_exclusive() {
        let j = |a, m, d| NaiveDate::from_ymd_opt(a, m, d).expect("date");
        assert_eq!(
            bornes_du_mois(j(2026, 12, 14)),
            ("2026-12-01".into(), "2027-01-01".into())
        );
        assert_eq!(
            bornes_du_mois(j(2026, 2, 28)),
            ("2026-02-01".into(), "2026-03-01".into())
        );
    }
}
