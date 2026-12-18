//! Routes HTTP : interface servie, garde CSRF, MCP en HTTP.

use std::path::PathBuf;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_services::reglages::Secours;
use tower::ServiceExt;

fn routeur() -> axum::Router {
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let mut connecteurs = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    connecteurs.boite_imposee = None;
    let (app, _) = application_en_memoire(connecteurs, Secours::default(), 1.5).expect("application");
    tamis_http::routeur(app)
}

async fn statut(requete: Request<Body>) -> StatusCode {
    routeur().oneshot(requete).await.expect("réponse").status()
}

#[tokio::test]
async fn interface_et_api_servies() {
    assert_eq!(
        statut(Request::get("/").body(Body::empty()).expect("req")).await,
        StatusCode::OK
    );
    assert_eq!(
        statut(Request::get("/js/main.js").body(Body::empty()).expect("req")).await,
        StatusCode::OK
    );
    assert_eq!(
        statut(Request::get("/api/compteur").body(Body::empty()).expect("req")).await,
        StatusCode::OK
    );
    assert_eq!(
        statut(Request::get("/../Cargo.toml").body(Body::empty()).expect("req")).await,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn action_sans_en_tete_refusee() {
    let r = Request::post("/api/collecte").body(Body::empty()).expect("req");
    assert_eq!(statut(r).await, StatusCode::FORBIDDEN);
}

/// GARDE — ne pas supprimer : protège la garde zéro fuite. Voir AGENTS.md.
#[tokio::test]
async fn garde_autre_origine_refusee() {
    let r = Request::post("/api/collecte")
        .header("x-tamis", "1")
        .header("host", "127.0.0.1:8890")
        .header("origin", "https://site-malveillant.example")
        .body(Body::empty())
        .expect("req");
    assert_eq!(statut(r).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn collecte_puis_depot_sans_gmail_est_une_erreur_visible() {
    let app = routeur();
    let r = Request::post("/api/collecte")
        .header("x-tamis", "1")
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .expect("req");
    assert_eq!(
        app.clone().oneshot(r).await.expect("réponse").status(),
        StatusCode::OK
    );
    let r = Request::put("/api/profil")
        .header("x-tamis", "1")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"texte":"Inès\nPython"}"#))
        .expect("req");
    assert_eq!(
        app.clone().oneshot(r).await.expect("réponse").status(),
        StatusCode::OK
    );
    let r = Request::put("/api/offres/glassdoor-1010345803504/brouillon")
        .header("x-tamis", "1")
        .header("content-type", "application/json")
        .body(Body::from(
            r#"{"objet":"Candidature","lettre":"Bonjour","cv_adapte":"Inès, Python"}"#,
        ))
        .expect("req");
    assert_eq!(
        app.clone().oneshot(r).await.expect("réponse").status(),
        StatusCode::OK
    );
    let r = Request::post("/api/offres/glassdoor-1010345803504/brouillon/gmail")
        .header("x-tamis", "1")
        .body(Body::empty())
        .expect("req");
    assert_eq!(
        app.oneshot(r).await.expect("réponse").status(),
        StatusCode::BAD_GATEWAY
    );
}

#[tokio::test]
async fn mcp_en_http() {
    let r = Request::post("/mcp")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#))
        .expect("req");
    assert_eq!(statut(r).await, StatusCode::OK);
}

/// GARDE — ne pas supprimer : protège la garde zéro fuite. Voir AGENTS.md.
#[tokio::test]
async fn garde_hote_non_local_refuse_meme_en_lecture() {
    // DNS rebinding : la page d'un autre site, re-pointée vers 127.0.0.1, envoie son propre Host.
    let lecture = Request::get("/api/profil")
        .header("host", "piege.example:8890")
        .body(Body::empty())
        .expect("req");
    assert_eq!(statut(lecture).await, StatusCode::FORBIDDEN);
    let action = Request::post("/api/collecte")
        .header("host", "piege.example:8890")
        .header("origin", "http://piege.example:8890")
        .header("x-tamis", "1")
        .body(Body::empty())
        .expect("req");
    assert_eq!(statut(action).await, StatusCode::FORBIDDEN);
    for hote in ["127.0.0.1:8890", "localhost:8890", "[::1]:8890", "localhost"] {
        let r = Request::get("/api/compteur")
            .header("host", hote)
            .body(Body::empty())
            .expect("req");
        assert_eq!(statut(r).await, StatusCode::OK, "{hote}");
    }
}

/// GARDE — ne pas supprimer : protège la garde zéro fuite. Voir AGENTS.md.
#[tokio::test]
async fn garde_chaque_fichier_de_l_interface_est_servi() {
    // Un module JS ajouté dans web/ mais oublié dans la liste embarquée casse toute l'interface.
    fn fichiers(dossier: &std::path::Path, racine: &std::path::Path, sortie: &mut Vec<String>) {
        for e in std::fs::read_dir(dossier).expect("dossier web").flatten() {
            let p = e.path();
            if p.is_dir() {
                fichiers(&p, racine, sortie);
            } else if let Ok(relatif) = p.strip_prefix(racine) {
                sortie.push(format!("/{}", relatif.display()));
            }
        }
    }
    let racine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web");
    let mut liste = Vec::new();
    fichiers(&racine, &racine, &mut liste);
    assert!(liste.len() > 20);
    for chemin in liste {
        let r = Request::get(chemin.as_str()).body(Body::empty()).expect("req");
        assert_eq!(statut(r).await, StatusCode::OK, "{chemin} non servi");
    }
}

/// Carte sans appréciation : attributs de filtre présents, aucun % (jamais sans exigences derrière).
#[tokio::test]
async fn cartes_avec_attributs_de_filtre_sans_pourcentage_invente() {
    let app = routeur();
    let r = Request::post("/api/collecte")
        .header("x-tamis", "1")
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .expect("req");
    assert_eq!(
        app.clone().oneshot(r).await.expect("réponse").status(),
        StatusCode::OK
    );
    let r = Request::get("/api/offres").body(Body::empty()).expect("req");
    let corps = app.oneshot(r).await.expect("réponse").into_body();
    let octets = axum::body::to_bytes(corps, 1 << 22).await.expect("corps");
    let v: serde_json::Value = serde_json::from_slice(&octets).expect("JSON");
    assert_eq!(v["avec_cv"], false);
    let offres = v["offres"].as_array().expect("offres");
    assert!(!offres.is_empty());
    for o in offres {
        assert!(o["score"].is_null(), "aucun % sans appréciation ni CV");
        assert_eq!(o["source"], "glassdoor");
        assert!(o["attributs"]["teletravail"].is_string());
        assert!(o["attributs"]["contrats"].is_array());
    }
}
