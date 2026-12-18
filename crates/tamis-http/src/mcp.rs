//! MCP en HTTP local (« streamable HTTP », réponses JSON simples).

use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::Etat;

/// `POST /mcp` : un message (ou un lot) JSON-RPC.
pub async fn appel(State(etat): State<Etat>, corps: String) -> Response {
    match etat.mcp.traiter_texte(&corps).await {
        Some(reponse) => ([(header::CONTENT_TYPE, "application/json")], reponse.to_string()).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

/// `GET /mcp` : pas de flux d'événements serveur dans cette version.
pub async fn flux_absent() -> StatusCode {
    StatusCode::METHOD_NOT_ALLOWED
}
