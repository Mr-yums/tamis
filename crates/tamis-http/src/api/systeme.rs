//! Routes générales : état, compteur, journal, historique des collectes.

use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::erreur::ResultatHttp;
use crate::Etat;

/// `GET /api/etat`
pub async fn etat(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    let (boite, boite_reelle) = e.app.brouillons.boite().await?;
    let profil = e.app.profils.profil().await?;
    let reglages = e.app.reglages.etat().await?;
    Ok(Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "boite": boite,
        "boite_reelle": boite_reelle,
        "tarif_pour_mille_usd": e.app.collecte.tarif(),
        "profil": profil.map(|p| p.nom),
        "configuration": reglages["configure"],
    })))
}

/// `GET /api/compteur` : compteur + crédits Bright Data du mois (compteur de Tamis, plafond réglé,
/// offre gratuite publiée, restants selon le dernier relevé réel gardé en mémoire, sans appel).
pub async fn compteur(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    let c = e.app.compteurs.compteur().await?;
    let mut v = json!(c);
    v["credits"] = e.app.reglages.etat_credits().await?;
    v["credits"]["gratuits_restants_compte"] = json!(e.app.consommation.restants_connus());
    Ok(Json(v))
}

/// `GET /api/journal`
pub async fn journal(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    let j = e.app.journal(60).await?;
    Ok(Json(json!({"journal": j})))
}

/// `GET /api/collectes`
pub async fn collectes(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    let c = e.app.collectes().await?;
    Ok(Json(json!({"collectes": c})))
}
