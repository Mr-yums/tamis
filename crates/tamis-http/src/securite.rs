//! Garde contre les requêtes d'un autre site (CSRF) : toute action
//! (méthode autre que GET) doit venir de la même origine ; l'interface ajoute l'en-tête `X-Tamis`.
//! Garde contre le « DNS rebinding » : un site qui fait pointer son propre nom vers 127.0.0.1
//! devient « même origine » ; toute requête dont l'en-tête `Host` n'est pas local est donc refusée.

use axum::extract::Request;
use axum::http::{header, HeaderMap, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

fn meme_origine(entetes: &HeaderMap) -> bool {
    let Some(origine) = entetes.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        // Pas d'en-tête Origin : client non navigateur (agent MCP, curl) → accepté.
        return true;
    };
    let hote = entetes
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    origine
        .split_once("://")
        .is_some_and(|(_, reste)| !hote.is_empty() && reste == hote)
}

/// Nom d'hôte sans le port (« 127.0.0.1:8890 » → « 127.0.0.1 », « [::1]:8890 » → « [::1] »).
fn sans_port(hote: &str) -> &str {
    hote.rsplit_once(':').map_or(hote, |(n, port)| {
        if port.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() {
            n
        } else {
            hote
        }
    })
}

fn nom_local(hote: &str) -> bool {
    matches!(sans_port(hote), "127.0.0.1" | "localhost" | "[::1]")
}

/// `Host` absent (client non navigateur) ou local. Un navigateur envoie toujours `Host`.
fn hote_local(entetes: &HeaderMap) -> bool {
    entetes
        .get(header::HOST)
        .is_none_or(|v| v.to_str().is_ok_and(nom_local))
}

/// Origine présente, locale (127.0.0.1, localhost, [::1]) et identique à l'hôte.
fn origine_locale(entetes: &HeaderMap) -> bool {
    let Some(origine) = entetes.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some(hote) = origine.strip_prefix("http://") else {
        return false;
    };
    nom_local(hote) && meme_origine(entetes)
}

/// Garde renforcée des réglages : POST seulement, en-tête `X-Tamis-Reglages: 1`, origine locale.
fn garde_reglages(requete: &Request) -> Option<Response> {
    let refus = |m: &'static str| Some((StatusCode::FORBIDDEN, m).into_response());
    if requete.method() != Method::POST {
        return Some((StatusCode::METHOD_NOT_ALLOWED, "réglages : POST seulement").into_response());
    }
    let entetes = requete.headers();
    if entetes.get("x-tamis-reglages").and_then(|v| v.to_str().ok()) != Some("1") {
        return refus("réglages : en-tête X-Tamis-Reglages manquant");
    }
    if !origine_locale(entetes) {
        return refus("réglages : origine locale exigée");
    }
    None
}

/// Middleware de garde.
pub async fn garde(requete: Request, suite: Next) -> Response {
    if !hote_local(requete.headers()) {
        return (StatusCode::FORBIDDEN, "hôte refusé : Tamis ne répond qu'en local").into_response();
    }
    if requete.uri().path().starts_with("/api/reglages") {
        if let Some(refus) = garde_reglages(&requete) {
            return refus;
        }
        return suite.run(requete).await;
    }
    let m = requete.method().clone();
    if m == Method::GET || m == Method::HEAD {
        return suite.run(requete).await;
    }
    let entetes = requete.headers();
    if !meme_origine(entetes) {
        return (StatusCode::FORBIDDEN, "origine refusée").into_response();
    }
    let est_mcp = requete.uri().path() == "/mcp";
    if !est_mcp && entetes.get("x-tamis").is_none() {
        return (StatusCode::FORBIDDEN, "en-tête X-Tamis manquant").into_response();
    }
    suite.run(requete).await
}
