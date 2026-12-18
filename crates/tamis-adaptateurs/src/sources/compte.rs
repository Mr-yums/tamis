//! Test GRATUIT de la clé Bright Data : lecture des zones actives du compte
//! (`GET /zone/get_active_zones`, API de gestion : aucune recherche, aucune collecte, aucun crédit).
//! Dit aussi si la zone choisie pour la recherche web existe.

use std::time::Duration;

use serde_json::Value;
use tamis_services::ports::Verification;

use crate::secret::Secret;
use crate::sources::refus::RefusCle;

/// Noms des zones lus dans la réponse (`[{"name": …, "type": …}]`).
fn noms_de_zones(v: &Value) -> Option<Vec<String>> {
    Some(
        v.as_array()?
            .iter()
            .filter_map(|z| z.get("name").and_then(Value::as_str).map(str::to_string))
            .collect(),
    )
}

/// Teste la clé et la présence de `zone` (vide = pas encore choisie).
pub async fn verifier_cle(cle: &Secret, api: &str, zone: &str) -> Verification {
    let portee = "zones actives du compte (lecture seule : aucune recherche, aucun crédit)".to_string();
    let url = format!("{}/zone/get_active_zones", api.trim_end_matches('/'));
    let reponse = reqwest::Client::new()
        .get(url)
        .bearer_auth(cle.exposer())
        .timeout(Duration::from_secs(20))
        .send()
        .await;
    let echec = |message: String| Verification {
        reussie: false,
        portee: portee.clone(),
        message,
    };
    let r =
        match reponse {
            Err(_) => return Verification {
                reussie: false,
                portee: "format seulement".into(),
                message:
                    "Bright Data injoignable depuis cette machine : seul le format de la clé a été vérifié."
                        .into(),
            },
            Ok(r) => r,
        };
    let r = match RefusCle::depuis(r, cle).await {
        Err(refus) => return echec(refus.message()),
        Ok(r) if !r.status().is_success() => {
            return echec(format!("Bright Data répond {} : réessaie plus tard.", r.status()))
        }
        Ok(r) => r,
    };
    let Some(zones) = r.json::<Value>().await.ok().as_ref().and_then(noms_de_zones) else {
        return echec(
            "Clé acceptée, mais la liste des zones est illisible : rien n'est conclu sur la zone.".into(),
        );
    };
    let liste = if zones.is_empty() {
        "aucune zone active".to_string()
    } else {
        zones.join(", ")
    };
    match (zone.is_empty(), zones.iter().any(|z| z == zone)) {
        (true, _) => Verification {
            reussie: true,
            portee,
            message: format!(
                "Clé acceptée. Zones de ton compte : {liste}. Indique ta zone Web Unlocker pour la recherche web."
            ),
        },
        (false, true) => Verification {
            reussie: true,
            portee,
            message: format!("Clé acceptée, zone « {zone} » trouvée et active."),
        },
        (false, false) => echec(format!(
            "Clé acceptée, mais la zone « {zone} » n'est pas active sur ce compte (zones actives : {liste})."
        )),
    }
}
