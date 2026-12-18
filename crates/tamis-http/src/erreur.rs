//! Traduction des erreurs de service en réponses HTTP lisibles.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;
use tamis_services::ErreurService;

/// Erreur renvoyée au navigateur : `{"erreur": "..."}` avec le bon statut.
pub struct ErreurHttp(pub ErreurService);

impl From<ErreurService> for ErreurHttp {
    fn from(e: ErreurService) -> Self {
        Self(e)
    }
}

impl IntoResponse for ErreurHttp {
    fn into_response(self) -> Response {
        let statut = match &self.0 {
            ErreurService::Domaine(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ErreurService::Introuvable(_) => StatusCode::NOT_FOUND,
            ErreurService::Refus(_) => StatusCode::FORBIDDEN,
            ErreurService::ConfirmationRequise(_) => StatusCode::CONFLICT,
            ErreurService::Source(_) | ErreurService::Boite(_) => StatusCode::BAD_GATEWAY,
            ErreurService::Stockage(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if statut == StatusCode::INTERNAL_SERVER_ERROR {
            tracing::error!("{}", self.0);
        }
        (statut, Json(json!({"erreur": self.0.to_string()}))).into_response()
    }
}

/// Résultat d'une route.
pub type ResultatHttp<T> = Result<T, ErreurHttp>;
