//! Routes de la rédaction : modèle de base sans IA, messages types, CV en pièce jointe, brouillon
//! ouvert dans Gmail par le candidat. Rien n'est envoyé.

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tamis_domaine::redaction::ModeleMessage;
use tamis_domaine::{Genre, VoieGmail};
use tamis_services::Acteur;

use crate::erreur::{ErreurHttp, ResultatHttp};
use crate::Etat;

/// Corps facultatif de `POST …/brouillon/modele`.
#[derive(Debug, Default, Deserialize)]
pub struct DemandeModele {
    #[serde(default)]
    genre: Option<Genre>,
    #[serde(default)]
    modele_id: Option<String>,
}

/// `POST /api/offres/:id/brouillon/modele` : brouillon de départ sans IA (lettre de base ou message type).
pub async fn modele(
    State(e): State<Etat>,
    Path(id): Path<String>,
    corps: Option<Json<DemandeModele>>,
) -> ResultatHttp<Json<Value>> {
    let d = corps.map(|Json(d)| d).unwrap_or_default();
    let b = e
        .app
        .redaction
        .modele_de_base(&id, d.genre, d.modele_id.as_deref(), &Acteur::Humain)
        .await?;
    Ok(Json(json!({"brouillon": b})))
}

/// Format de `GET …/brouillon/cv`.
#[derive(Debug, Deserialize)]
pub struct Format {
    format: Option<String>,
}

/// `GET /api/offres/:id/brouillon/cv?format=pdf|md` : le CV adapté à joindre à la main.
pub async fn cv(
    State(e): State<Etat>,
    Path(id): Path<String>,
    Query(f): Query<Format>,
) -> Result<Response, ErreurHttp> {
    let pj = e
        .app
        .brouillons
        .piece_jointe(&id, f.format.as_deref().unwrap_or("pdf"))
        .await?;
    Ok((
        [
            (header::CONTENT_TYPE, pj.mime.to_string()),
            (header::CONTENT_DISPOSITION, super::fichier::disposition(&pj.nom)),
        ],
        pj.octets,
    )
        .into_response())
}

/// `POST /api/offres/:id/brouillon/gmail-ouvert` : le candidat a ouvert le brouillon dans Gmail.
pub async fn gmail_ouvert(State(e): State<Etat>, Path(id): Path<String>) -> ResultatHttp<Json<Value>> {
    let b = e
        .app
        .brouillons
        .confirmer_gmail(&id, &Acteur::Humain, VoieGmail::Manuelle)
        .await?;
    Ok(Json(json!({"brouillon": b, "envoye": false})))
}

/// `GET /api/messages-types`
pub async fn messages_types(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    Ok(Json(
        json!({"messages_types": e.app.redaction.messages_types().await?}),
    ))
}

/// `PUT /api/messages-types` : ajoute ou remplace un message type.
pub async fn enregistrer_message_type(
    State(e): State<Etat>,
    Json(m): Json<ModeleMessage>,
) -> ResultatHttp<Json<Value>> {
    let liste = e
        .app
        .redaction
        .enregistrer_message_type(m, &Acteur::Humain)
        .await?;
    Ok(Json(json!({"messages_types": liste})))
}

/// `DELETE /api/messages-types/:id`
pub async fn supprimer_message_type(
    State(e): State<Etat>,
    Path(id): Path<String>,
) -> ResultatHttp<Json<Value>> {
    let liste = e
        .app
        .redaction
        .supprimer_message_type(&id, &Acteur::Humain)
        .await?;
    Ok(Json(json!({"messages_types": liste})))
}
