//! Parcours de l'API Bright Data contre un serveur SIMULÉ (aucun appel
//! payant) : déclenchement → suivi → téléchargement, avec le vrai snapshot comme réponse.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tamis_adaptateurs::sources::compte::verifier_cle;
use tamis_adaptateurs::sources::ScraperBrightData;
use tamis_adaptateurs::Secret;
use tamis_domaine::{Fraicheur, Recherche as Criteres};
use tamis_services::ports::SourceOffres;

#[derive(Clone)]
struct Etat {
    suivis: Arc<AtomicU32>,
    snapshot: Arc<String>,
}

fn autorise(h: &HeaderMap) -> bool {
    h.get("authorization").and_then(|v| v.to_str().ok()) == Some("Bearer cle-de-test")
}

async fn lancer() -> String {
    let snapshot = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples/snapshot-glassdoor-lyon-20.json"),
    )
    .expect("snapshot");
    let etat = Etat {
        suivis: Arc::default(),
        snapshot: Arc::new(snapshot),
    };
    let app = Router::new()
        .route(
            "/datasets/v3/trigger",
            post(|h: HeaderMap, Json(corps): Json<Value>| async move {
                if !autorise(&h) {
                    return (StatusCode::UNAUTHORIZED, Json(json!({})));
                }
                // Format documenté : {"input": [...], "limit_per_input": n} dans le corps.
                assert_eq!(corps["input"][0]["keyword"], "développeur python");
                assert_eq!(corps["limit_per_input"], 20);
                (StatusCode::OK, Json(json!({"snapshot_id": "sd_test"})))
            }),
        )
        .route(
            "/zone/get_active_zones",
            get(|h: HeaderMap| async move {
                if autorise(&h) {
                    (
                        StatusCode::OK,
                        Json(json!([{"name": "tamis_unlocker", "type": "unblocker"}])),
                    )
                } else {
                    (StatusCode::UNAUTHORIZED, Json(json!({})))
                }
            }),
        )
        .route(
            "/datasets/v3/progress/sd_test",
            get(|State(e): State<Etat>| async move {
                let n = e.suivis.fetch_add(1, Ordering::SeqCst);
                Json(json!({"status": if n < 1 { "running" } else { "ready" }}))
            }),
        )
        .route(
            "/datasets/v3/snapshot/sd_test",
            get(|State(e): State<Etat>| async move { e.snapshot.as_str().to_owned() }),
        )
        .with_state(etat);
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let adresse = format!("http://{}", ecouteur.local_addr().expect("adresse"));
    tokio::spawn(async move { axum::serve(ecouteur, app).await });
    adresse
}

fn source(api: &str, cle: &str) -> ScraperBrightData {
    ScraperBrightData::glassdoor(Secret::new(cle), api)
        .avec_attente(Duration::from_secs(5), Duration::from_millis(10))
}

fn criteres() -> Criteres {
    Criteres {
        mots_cles: "développeur python".into(),
        lieu: "Lyon".into(),
        pays: "FR".into(),
        nombre: 20,
        fraicheur: Fraicheur::Toutes,
        contrats: vec![],
        mode: tamis_domaine::Mode::Emploi,
    }
}

#[tokio::test]
async fn parcours_complet_simule() {
    let api = lancer().await;
    let lot = source(&api, "cle-de-test")
        .collecter(Some(&criteres()))
        .await
        .expect("collecte simulée");
    assert_eq!(lot.enregistrements, 20);
    assert!(lot.offres.iter().all(|o| !o.texte.is_empty()));
}

#[tokio::test]
async fn cle_refusee_message_clair_sans_la_cle() {
    let api = lancer().await;
    let erreur = source(&api, "mauvaise-cle-xyz")
        .collecter(Some(&criteres()))
        .await
        .expect_err("refus");
    assert!(erreur.0.contains("Clé invalide"), "{}", erreur.0);
    assert!(!erreur.0.contains("mauvaise-cle-xyz"));
}

#[tokio::test]
async fn test_de_cle_gratuit_sans_collecte() {
    let api = lancer().await;
    let cle = Secret::new("cle-de-test");
    let ok = verifier_cle(&cle, &api, "tamis_unlocker").await;
    assert!(ok.reussie, "{}", ok.message);
    assert!(ok.portee.contains("aucun crédit"));
    let sans_zone = verifier_cle(&cle, &api, "").await;
    assert!(sans_zone.reussie && sans_zone.message.contains("tamis_unlocker"));
    let mauvaise_zone = verifier_cle(&cle, &api, "autre_zone").await;
    assert!(!mauvaise_zone.reussie && mauvaise_zone.message.contains("pas active"));
    let refus = verifier_cle(&Secret::new("mauvaise-cle-xyz-123"), &api, "").await;
    assert!(!refus.reussie);
    assert!(!refus.message.contains("mauvaise-cle"));
    let injoignable = verifier_cle(&cle, "http://127.0.0.1:9", "").await;
    assert_eq!(injoignable.portee, "format seulement");
}
