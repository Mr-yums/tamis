//! Routes des brouillons : édition par l'humain et dépôt dans Gmail.

use axum::extract::{Path, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tamis_domaine::BrouillonPropose;
use tamis_services::Acteur;

use crate::erreur::ResultatHttp;
use crate::Etat;

/// `PUT /api/offres/:id/brouillon`
pub async fn enregistrer(
    State(e): State<Etat>,
    Path(id): Path<String>,
    Json(b): Json<BrouillonPropose>,
) -> ResultatHttp<Json<Value>> {
    let b = e.app.brouillons.enregistrer(&id, b, &Acteur::Humain).await?;
    Ok(Json(json!({"brouillon": b})))
}

/// Corps facultatif d'un dépôt : `{"redeposer": true}` confirme un second dépôt.
#[derive(Debug, Default, Deserialize)]
pub struct DemandeDepot {
    #[serde(default)]
    redeposer: bool,
}

impl DemandeDepot {
    /// Vrai si l'humain a confirmé le redépôt.
    pub fn redeposer(corps: Option<Json<Self>>) -> bool {
        corps.is_some_and(|Json(d)| d.redeposer)
    }
}

/// `POST /api/offres/:id/brouillon/gmail` (409 si déjà déposé et non confirmé)
pub async fn deposer(
    State(e): State<Etat>,
    Path(id): Path<String>,
    corps: Option<Json<DemandeDepot>>,
) -> ResultatHttp<Json<Value>> {
    let redeposer = DemandeDepot::redeposer(corps);
    let b = e.app.brouillons.deposer(&id, &Acteur::Humain, redeposer).await?;
    let (boite, reelle) = e.app.brouillons.boite().await?;
    Ok(Json(
        json!({"brouillon": b, "boite": boite, "boite_reelle": reelle, "envoye": false}),
    ))
}
