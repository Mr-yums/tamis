//! Routes de l'écran Réglages. Toutes en POST, protégées par `securite::garde_reglages` (en-tête
//! dédié + origine locale). Aucune réponse ne contient de secret : seulement « •••• 4 derniers ».

use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tamis_services::reglages::Plafonds;
use tamis_services::sources::ReglagesSources;
use tamis_services::Acteur;

use crate::erreur::ResultatHttp;
use crate::Etat;

/// Corps commun (tous les champs facultatifs).
#[derive(Deserialize, Default)]
pub struct Saisie {
    #[serde(default)]
    cle: Option<String>,
    #[serde(default)]
    adresse: Option<String>,
    #[serde(default)]
    mot_de_passe: Option<String>,
    #[serde(default)]
    zone: Option<String>,
}

/// `POST /api/reglages`
pub async fn lire(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    Ok(Json(json!({"reglages": e.app.reglages.etat().await?})))
}

/// `POST /api/reglages/brightdata`
pub async fn brightdata(State(e): State<Etat>, Json(s): Json<Saisie>) -> ResultatHttp<Json<Value>> {
    let r = e
        .app
        .reglages
        .enregistrer_brightdata(s.cle.as_deref().unwrap_or_default(), &Acteur::Humain)
        .await?;
    e.app.consommation.invalider();
    Ok(Json(json!({"reglages": r})))
}

/// `POST /api/reglages/zone` : zone Web Unlocker de la recherche web gratuite.
pub async fn zone(State(e): State<Etat>, Json(s): Json<Saisie>) -> ResultatHttp<Json<Value>> {
    let r = e
        .app
        .reglages
        .changer_zone(s.zone.as_deref().unwrap_or_default(), &Acteur::Humain)
        .await?;
    Ok(Json(json!({"reglages": r})))
}

/// `POST /api/reglages/brightdata/supprimer`
pub async fn brightdata_supprimer(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    Ok(Json(
        json!({"reglages": e.app.reglages.supprimer_brightdata(&Acteur::Humain).await?}),
    ))
}

/// `POST /api/reglages/brightdata/tester`
pub async fn brightdata_tester(State(e): State<Etat>, Json(s): Json<Saisie>) -> ResultatHttp<Json<Value>> {
    let v = e.app.reglages.tester_brightdata(s.cle.as_deref()).await?;
    Ok(Json(json!({"verification": v})))
}

/// `POST /api/reglages/gmail`
pub async fn gmail(State(e): State<Etat>, Json(s): Json<Saisie>) -> ResultatHttp<Json<Value>> {
    let r = e
        .app
        .reglages
        .enregistrer_gmail(s.adresse.as_deref(), s.mot_de_passe.as_deref(), &Acteur::Humain)
        .await?;
    Ok(Json(json!({"reglages": r})))
}

/// `POST /api/reglages/gmail/supprimer`
pub async fn gmail_supprimer(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    Ok(Json(
        json!({"reglages": e.app.reglages.supprimer_gmail(&Acteur::Humain).await?}),
    ))
}

/// `POST /api/reglages/gmail/tester`
pub async fn gmail_tester(State(e): State<Etat>, Json(s): Json<Saisie>) -> ResultatHttp<Json<Value>> {
    let v = e
        .app
        .reglages
        .tester_gmail(s.adresse.as_deref(), s.mot_de_passe.as_deref())
        .await?;
    Ok(Json(json!({"verification": v})))
}

/// `POST /api/reglages/plafonds`
pub async fn plafonds(State(e): State<Etat>, Json(p): Json<Plafonds>) -> ResultatHttp<Json<Value>> {
    e.app.reglages.changer_plafonds(p, &Acteur::Humain).await?;
    Ok(Json(json!({"reglages": e.app.reglages.etat().await?})))
}

/// `POST /api/reglages/sources` : sources cochées et identifiants des jeux.
pub async fn sources(State(e): State<Etat>, Json(s): Json<ReglagesSources>) -> ResultatHttp<Json<Value>> {
    let r = e.app.reglages.changer_sources(s, &Acteur::Humain).await?;
    Ok(Json(json!({"reglages": r})))
}

/// `POST /api/reglages/consommation` : compteur local + relevé réel Bright Data (gardé 15 minutes).
pub async fn consommation(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    Ok(Json(json!({"consommation": e.app.consommation.lire().await?})))
}
