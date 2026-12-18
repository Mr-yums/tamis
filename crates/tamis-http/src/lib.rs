//! Interface HTTP de Tamis : API JSON pour l'interface web, fichiers
//! statiques embarqués dans le binaire, et point d'accès MCP (`POST /mcp`).

mod api;
mod erreur;
mod mcp;
mod securite;
mod statique;

use axum::middleware;
use axum::routing::delete;
use axum::routing::{get, post, put};
use axum::Router;
use tamis_mcp::ServeurMcp;
use tamis_services::Application;

/// État partagé par les routes.
#[derive(Clone)]
pub struct Etat {
    /// Application.
    pub app: Application,
    /// Serveur MCP (même application).
    pub mcp: ServeurMcp,
}

/// Construit le routeur complet.
pub fn routeur(app: Application) -> Router {
    let etat = Etat {
        mcp: ServeurMcp::new(app.clone()),
        app,
    };
    Router::new()
        .route("/api/etat", get(api::systeme::etat))
        .route("/api/compteur", get(api::systeme::compteur))
        .route("/api/journal", get(api::systeme::journal))
        .route("/api/collectes", get(api::systeme::collectes))
        .route("/api/collecte", post(api::collecte::collecter))
        .route("/api/collecte/options", get(api::collecte::options))
        .route("/api/collecte/estimation", post(api::collecte::estimer))
        .route(
            "/api/recherches",
            get(api::collecte::recherches).post(api::collecte::enregistrer),
        )
        .route("/api/recherches/:id", delete(api::collecte::supprimer))
        .route("/api/documents", get(api::documents::lister))
        .route(
            "/api/documents/:id",
            get(api::documents::lire)
                .put(api::documents::modifier)
                .delete(api::documents::supprimer),
        )
        .route("/api/documents/:id/telecharger", get(api::documents::telecharger))
        .route("/api/documents/:id/gmail", post(api::documents::deposer))
        .route("/api/reglages", post(api::reglages::lire))
        .route("/api/reglages/brightdata", post(api::reglages::brightdata))
        .route(
            "/api/reglages/brightdata/supprimer",
            post(api::reglages::brightdata_supprimer),
        )
        .route(
            "/api/reglages/brightdata/tester",
            post(api::reglages::brightdata_tester),
        )
        .route("/api/reglages/zone", post(api::reglages::zone))
        .route("/api/reglages/gmail", post(api::reglages::gmail))
        .route(
            "/api/reglages/gmail/supprimer",
            post(api::reglages::gmail_supprimer),
        )
        .route("/api/reglages/gmail/tester", post(api::reglages::gmail_tester))
        .route("/api/reglages/plafonds", post(api::reglages::plafonds))
        .route("/api/reglages/sources", post(api::reglages::sources))
        .route("/api/reglages/consommation", post(api::reglages::consommation))
        .route("/api/offres", get(api::offres::lister))
        .route("/api/offres/:id", get(api::offres::lire))
        .route("/api/offres/:id/colonne", post(api::offres::deplacer))
        .route("/api/offres/:id/brouillon", put(api::brouillons::enregistrer))
        .route("/api/offres/:id/brouillon/gmail", post(api::brouillons::deposer))
        .route("/api/offres/:id/brouillon/modele", post(api::redaction::modele))
        .route("/api/offres/:id/brouillon/cv", get(api::redaction::cv))
        .route("/api/offres/:id/brouillon/gmail-ouvert", post(api::redaction::gmail_ouvert))
        .route(
            "/api/messages-types",
            get(api::redaction::messages_types).put(api::redaction::enregistrer_message_type),
        )
        .route("/api/messages-types/:id", delete(api::redaction::supprimer_message_type))
        .route("/api/profil", get(api::profil::lire).put(api::profil::importer))
        .route("/api/profil/fiche", put(api::profil::fiche))
        .route("/api/profil/mode", put(api::profil::mode))
        .route("/api/criteres", put(api::profil::criteres))
        .route("/mcp", post(mcp::appel).get(mcp::flux_absent))
        .fallback(statique::servir)
        .layer(middleware::from_fn(securite::garde))
        .with_state(etat)
}
