//! Routes de la bibliothèque de documents.

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tamis_domaine::RefDocument;
use tamis_services::{Acteur, ErreurService};

use crate::erreur::{ErreurHttp, ResultatHttp};
use crate::Etat;

/// `GET /api/documents`
pub async fn lister(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    Ok(Json(json!({"documents": e.app.documents.lister().await?})))
}

/// `GET /api/documents/:id`
pub async fn lire(State(e): State<Etat>, Path(id): Path<String>) -> ResultatHttp<Json<Value>> {
    Ok(Json(e.app.documents.lire(&id).await?))
}

/// Corps d'une modification.
#[derive(Deserialize)]
pub struct Texte {
    texte: String,
}

/// `PUT /api/documents/:id`
pub async fn modifier(
    State(e): State<Etat>,
    Path(id): Path<String>,
    Json(t): Json<Texte>,
) -> ResultatHttp<Json<Value>> {
    Ok(Json(
        e.app.documents.modifier(&id, &t.texte, &Acteur::Humain).await?,
    ))
}

/// `DELETE /api/documents/:id`
pub async fn supprimer(State(e): State<Etat>, Path(id): Path<String>) -> ResultatHttp<Json<Value>> {
    let s = e.app.documents.supprimer(&id, &Acteur::Humain).await?;
    Ok(Json(json!({"suppression": s})))
}

/// Format de téléchargement.
#[derive(Deserialize)]
pub struct Format {
    #[serde(default)]
    format: Option<String>,
}

/// `GET /api/documents/:id/telecharger?format=md|txt`
pub async fn telecharger(
    State(e): State<Etat>,
    Path(id): Path<String>,
    Query(f): Query<Format>,
) -> Result<Response, ErreurHttp> {
    let fichier = e
        .app
        .documents
        .telecharger(&id, f.format.as_deref().unwrap_or("md"))
        .await?;
    let disposition = super::fichier::disposition(&fichier.nom);
    Ok((
        [
            (header::CONTENT_TYPE, fichier.mime.to_string()),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        fichier.contenu,
    )
        .into_response())
}

/// `POST /api/documents/:id/gmail` : dépose le brouillon de l'offre liée (CV adapté + lettre).
pub async fn deposer(
    State(e): State<Etat>,
    Path(id): Path<String>,
    corps: Option<Json<super::brouillons::DemandeDepot>>,
) -> ResultatHttp<Json<Value>> {
    let redeposer = super::brouillons::DemandeDepot::redeposer(corps);
    let offre = match RefDocument::lire(&id) {
        Some(RefDocument::CvAdapte(o) | RefDocument::Lettre(o)) => o,
        _ => {
            return Err(ErreurService::Refus(
                "seuls un CV adapté ou une lettre se déposent dans Gmail".into(),
            )
            .into())
        }
    };
    let b = e
        .app
        .brouillons
        .deposer(&offre, &Acteur::Humain, redeposer)
        .await?;
    let (boite, reelle) = e.app.brouillons.boite().await?;
    Ok(Json(
        json!({"brouillon": b, "boite": boite, "boite_reelle": reelle, "envoye": false}),
    ))
}
