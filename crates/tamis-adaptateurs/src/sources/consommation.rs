//! Relevé RÉEL de la consommation Bright Data (API de gestion du compte, lecture seule, aucun crédit) :
//!
//! - `GET /zone/cost?zone=…&from=AAAA-MM-JJ&to=AAAA-MM-JJ` — doc :
//!   `https://docs.brightdata.com/api-reference/account-management-api/Get_the_total_cost_and_bandwidth_stats_for_a_Zone`.
//!   `to` est EXCLU (1er du mois suivant pour un mois entier). La réponse documentée donne `cost` et
//!   `bw` ; le nombre de requêtes (`custom.reqs_serp`) n'est pas documenté : lu s'il est présent,
//!   « inconnu » sinon. Cette route ne couvre PAS les jeux de données (Web Scraper API).
//! - `GET /trials/free_tier` — doc :
//!   `https://docs.brightdata.com/api-reference/account-management-api/Get_free_tier_credits`.
//!   `is_enabled`, `included_credits`, `used_credits`, `left_credits` ; exige une clé de niveau
//!   Admin ou Finance (droit `billing.read`).

use std::time::Duration;

use serde_json::Value;
use tamis_services::ports::{OffreGratuite, ReleveBrightData, StatutLecture, UsageZone};

use crate::secret::Secret;
use crate::sources::refus::{GenreRefus, RefusCle};

const DELAI: Duration = Duration::from_secs(15);

enum Reponse {
    Json(Value),
    Refusee(RefusCle),
    Echec(String),
}

async fn lire(client: &reqwest::Client, cle: &Secret, url: &str, params: &[(&str, &str)]) -> Reponse {
    let r = client
        .get(url)
        .query(params)
        .bearer_auth(cle.exposer())
        .timeout(DELAI)
        .send()
        .await;
    match r {
        Err(e) if e.is_timeout() => Reponse::Echec("Bright Data n'a pas répondu à temps".into()),
        Err(_) => Reponse::Echec("Bright Data injoignable depuis cette machine".into()),
        Ok(r) => match RefusCle::depuis(r, cle).await {
            Err(refus) => Reponse::Refusee(refus),
            Ok(r) if !r.status().is_success() => Reponse::Echec(format!("Bright Data répond {}", r.status())),
            Ok(r) => match r.json::<Value>().await {
                Ok(v) => Reponse::Json(v),
                Err(_) => Reponse::Echec("réponse illisible".into()),
            },
        },
    }
}

/// Lit l'usage d'une zone : requêtes (`custom.reqs_serp`) et coût (`cost`) additionnés sur les
/// entrées de la réponse ; une valeur absente d'une seule entrée rend le total inconnu.
#[must_use]
pub fn usage_zone(v: &Value) -> Option<(Option<u64>, Option<f64>)> {
    let entrees = v.as_object().filter(|o| !o.is_empty())?;
    let mut requetes = Some(0u64);
    let mut cout = Some(0.0f64);
    for e in entrees.values() {
        if !e.is_object() {
            return None;
        }
        let r = e
            .get("custom")
            .and_then(|c| c.get("reqs_serp"))
            .and_then(Value::as_u64);
        requetes = requetes.zip(r).map(|(a, b)| a + b);
        cout = cout
            .zip(e.get("cost").and_then(Value::as_f64))
            .map(|(a, b)| a + b);
    }
    Some((requetes, cout))
}

/// Lit les crédits gratuits ; `None` si aucun des champs attendus n'est présent.
#[must_use]
pub fn offre_gratuite(v: &Value) -> Option<OffreGratuite> {
    let n = |cle: &str| v.get(cle).and_then(Value::as_u64);
    let o = OffreGratuite {
        statut: StatutLecture::Ok,
        active: v.get("is_enabled").and_then(Value::as_bool),
        incluses: n("included_credits"),
        utilisees: n("used_credits"),
        restantes: n("left_credits"),
        message: None,
    };
    (o.active.is_some() || o.incluses.is_some() || o.restantes.is_some()).then_some(o)
}

fn offre_en_echec(statut: StatutLecture, message: &str) -> OffreGratuite {
    OffreGratuite {
        statut,
        active: None,
        incluses: None,
        utilisees: None,
        restantes: None,
        message: Some(message.into()),
    }
}

/// Relevé complet (deux appels de lecture).
pub async fn releve(cle: &Secret, api: &str, zone: &str, du: &str, au: &str) -> ReleveBrightData {
    let api = api.trim_end_matches('/');
    let client = reqwest::Client::new();
    let mut usage = UsageZone {
        statut: StatutLecture::NonConnecte,
        zone: zone.to_string(),
        requetes: None,
        cout_usd: None,
        message: Some("Aucune zone réglée : la recherche web n'a rien consommé.".into()),
    };
    if !zone.is_empty() {
        let params = [("zone", zone), ("from", du), ("to", au)];
        let (statut, message) = match lire(&client, cle, &format!("{api}/zone/cost"), &params).await {
            Reponse::Json(v) => match usage_zone(&v) {
                Some((r, c)) => {
                    usage.requetes = r;
                    usage.cout_usd = c;
                    (StatutLecture::Ok, None)
                }
                None => (
                    StatutLecture::Indisponible,
                    Some("format de réponse non reconnu".to_string()),
                ),
            },
            Reponse::Refusee(refus) => (StatutLecture::Refuse, Some(refus.message())),
            Reponse::Echec(m) => (StatutLecture::Indisponible, Some(m)),
        };
        usage.statut = statut;
        usage.message = message;
    }
    let gratuite = match lire(&client, cle, &format!("{api}/trials/free_tier"), &[]).await {
        Reponse::Json(v) => offre_gratuite(&v)
            .unwrap_or_else(|| offre_en_echec(StatutLecture::Indisponible, "format de réponse non reconnu")),
        Reponse::Refusee(refus) if refus.genre == GenreRefus::SansDroit => offre_en_echec(
            StatutLecture::Refuse,
            &refus.avec_motif(
                "ta clé n'a pas le droit de lire la facturation (niveau Admin ou Finance requis) : \
                 le solde reste visible dans ton tableau de bord Bright Data"
                    .into(),
            ),
        ),
        Reponse::Refusee(refus) => offre_en_echec(StatutLecture::Refuse, &refus.message()),
        Reponse::Echec(m) => offre_en_echec(StatutLecture::Indisponible, &m),
    };
    ReleveBrightData {
        zone: usage,
        offre_gratuite: gratuite,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn champ_absent_inconnu() {
        let v = json!({"compte": {"custom": {"reqs_serp": 12}, "cost": 0}});
        assert_eq!(usage_zone(&v), Some((Some(12), Some(0.0))));
        let sans = json!({"compte": {"back_m0": {"bw": 1, "cost": 0}}});
        assert_eq!(usage_zone(&sans), Some((None, None)));
        assert_eq!(usage_zone(&json!({})), None);
        assert_eq!(usage_zone(&json!([1])), None);
    }

    #[test]
    fn credits_gratuits() {
        let v =
            json!({"is_enabled": true, "included_credits": 5000, "used_credits": 3, "left_credits": 4997});
        let o = offre_gratuite(&v).expect("lisible");
        assert_eq!(o.restantes, Some(4997));
        assert!(offre_gratuite(&json!({"autre": 1})).is_none());
    }
}
