//! Fichiers de l'interface web, embarqués dans le binaire (aucune
//! construction Node : HTML, CSS et JavaScript simples).

use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};

macro_rules! fichiers {
    ($($chemin:literal => $type:literal),* $(,)?) => {
        const FICHIERS: &[(&str, &str, &str)] = &[
            $(($chemin, $type, include_str!(concat!("../../../web", $chemin)))),*
        ];
    };
}

fichiers! {
    "/index.html" => "text/html; charset=utf-8",
    "/favicon.svg" => "image/svg+xml",
    "/css/theme.css" => "text/css; charset=utf-8",
    "/css/base.css" => "text/css; charset=utf-8",
    "/css/entete.css" => "text/css; charset=utf-8",
    "/css/tableau.css" => "text/css; charset=utf-8",
    "/css/filtres.css" => "text/css; charset=utf-8",
    "/css/detail.css" => "text/css; charset=utf-8",
    "/css/panneaux.css" => "text/css; charset=utf-8",
    "/css/vues.css" => "text/css; charset=utf-8",
    "/css/tactile.css" => "text/css; charset=utf-8",
    "/css/reglages.css" => "text/css; charset=utf-8",
    "/css/collecte.css" => "text/css; charset=utf-8",
    "/css/documents.css" => "text/css; charset=utf-8",
    "/css/editeur.css" => "text/css; charset=utf-8",
    "/css/redaction.css" => "text/css; charset=utf-8",
    "/js/api.js" => "text/javascript; charset=utf-8",
    "/js/profil-fiche.js" => "text/javascript; charset=utf-8",
    "/js/collecte-sources.js" => "text/javascript; charset=utf-8",
    "/js/reglages-sources.js" => "text/javascript; charset=utf-8",
    "/js/reglages-ia.js" => "text/javascript; charset=utf-8",
    "/js/format.js" => "text/javascript; charset=utf-8",
    "/js/compteur.js" => "text/javascript; charset=utf-8",
    "/js/entete-textes.js" => "text/javascript; charset=utf-8",
    "/js/tableau.js" => "text/javascript; charset=utf-8",
    "/js/filtres.js" => "text/javascript; charset=utf-8",
    "/js/detail.js" => "text/javascript; charset=utf-8",
    "/js/brouillon.js" => "text/javascript; charset=utf-8",
    "/js/brouillon-gmail.js" => "text/javascript; charset=utf-8",
    "/js/gmail-url.js" => "text/javascript; charset=utf-8",
    "/js/messages-types.js" => "text/javascript; charset=utf-8",
    "/js/profil.js" => "text/javascript; charset=utf-8",
    "/js/activite.js" => "text/javascript; charset=utf-8",
    "/js/theme.js" => "text/javascript; charset=utf-8",
    "/js/vues.js" => "text/javascript; charset=utf-8",
    "/js/reglages.js" => "text/javascript; charset=utf-8",
    "/js/collecte.js" => "text/javascript; charset=utf-8",
    "/js/apercu.js" => "text/javascript; charset=utf-8",
    "/js/icones.js" => "text/javascript; charset=utf-8",
    "/js/documents.js" => "text/javascript; charset=utf-8",
    "/js/editeur.js" => "text/javascript; charset=utf-8",
    "/js/editeur-mesure.js" => "text/javascript; charset=utf-8",
    "/js/editeur-local.js" => "text/javascript; charset=utf-8",
    "/js/editeur-relief.js" => "text/javascript; charset=utf-8",
    "/js/depot-gmail.js" => "text/javascript; charset=utf-8",
    "/js/defilement.js" => "text/javascript; charset=utf-8",
    "/js/main.js" => "text/javascript; charset=utf-8",
}

/// Sert un fichier embarqué ; `/` donne l'interface.
pub async fn servir(uri: Uri) -> Response {
    let chemin = match uri.path() {
        "/" => "/index.html",
        autre => autre,
    };
    match FICHIERS.iter().find(|(c, _, _)| *c == chemin) {
        Some((_, type_mime, contenu)) => (
            [
                (header::CONTENT_TYPE, *type_mime),
                (header::CACHE_CONTROL, "no-cache"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            *contenu,
        )
            .into_response(),
        None => (StatusCode::NOT_FOUND, "introuvable").into_response(),
    }
}
