//! Routes de la rédaction : modèle de base sans IA, messages types, CV en PDF, brouillon ouvert dans Gmail.

use std::path::PathBuf;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::Value;
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_services::reglages::Secours;
use tower::ServiceExt;

const OFFRE: &str = "/api/offres/glassdoor-1010345803504";

async fn routeur_avec_cv() -> axum::Router {
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let connecteurs = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    let (app, _) = application_en_memoire(connecteurs, Secours::default(), 1.5).expect("application");
    let r = tamis_http::routeur(app);
    let cv = std::fs::read_to_string(exemples.join("cv-ines-garnier.md")).expect("CV");
    appel(&r, "POST", "/api/collecte", "{}").await;
    let corps = serde_json::json!({"texte": cv}).to_string();
    appel(&r, "PUT", "/api/profil", &corps).await;
    r
}

async fn appel(r: &axum::Router, methode: &str, chemin: &str, corps: &str) -> (StatusCode, Vec<u8>) {
    let requete = Request::builder()
        .method(methode)
        .uri(chemin)
        .header("x-tamis", "1")
        .header("content-type", "application/json")
        .body(Body::from(corps.to_string()))
        .expect("req");
    let reponse = r.clone().oneshot(requete).await.expect("réponse");
    let statut = reponse.status();
    let octets = axum::body::to_bytes(reponse.into_body(), 1 << 20)
        .await
        .expect("corps");
    (statut, octets.to_vec())
}

fn json(octets: &[u8]) -> Value {
    serde_json::from_slice(octets).expect("JSON")
}

#[tokio::test]
async fn modele_de_base_sans_ia_puis_cv_en_pdf_et_gmail_ouvert() {
    let r = routeur_avec_cv().await;
    let (statut, corps) = appel(&r, "POST", &format!("{OFFRE}/brouillon/modele"), "{}").await;
    assert_eq!(statut, StatusCode::OK, "{}", String::from_utf8_lossy(&corps));
    let b = json(&corps)["brouillon"].clone();
    assert_eq!(b["auteur"], "modèle de base (sans IA)");
    assert_eq!(b["genre"], "lettre");
    let lettre = b["lettre"].as_str().expect("lettre");
    assert!(
        lettre.contains("chez Ciril GROUP") && lettre.contains("[À compléter"),
        "{lettre}"
    );
    // Les passages à compléter sont signalés au candidat, sans bloquer.
    assert!(b["alertes"].to_string().contains("À compléter"));
    let (statut, pdf) = appel(&r, "GET", &format!("{OFFRE}/brouillon/cv?format=pdf"), "").await;
    assert_eq!(statut, StatusCode::OK);
    assert!(pdf.starts_with(b"%PDF-1.4"));
    let (statut, md) = appel(&r, "GET", &format!("{OFFRE}/brouillon/cv?format=md"), "").await;
    assert_eq!(statut, StatusCode::OK);
    assert!(String::from_utf8_lossy(&md).starts_with("# Inès Garnier"));
    let (statut, corps) = appel(&r, "POST", &format!("{OFFRE}/brouillon/gmail-ouvert"), "{}").await;
    assert_eq!(statut, StatusCode::OK);
    let v = json(&corps);
    assert_eq!(v["brouillon"]["voie"], "manuelle");
    assert_eq!(v["envoye"], false);
}

#[tokio::test]
async fn messages_types_modifiables_et_message_rempli() {
    let r = routeur_avec_cv().await;
    let (_, corps) = appel(&r, "GET", "/api/messages-types", "").await;
    assert_eq!(json(&corps)["messages_types"].as_array().expect("liste").len(), 3);
    let nouveau = r#"{"id":"suivi-salon","nom":"Après un salon","usage":"contact_reseau","objet":"{poste}","corps":"Bonjour,\n\nVotre besoin : {besoin}\n\n{apport}"}"#;
    let (statut, corps) = appel(&r, "PUT", "/api/messages-types", nouveau).await;
    assert_eq!(statut, StatusCode::OK, "{}", String::from_utf8_lossy(&corps));
    assert_eq!(json(&corps)["messages_types"].as_array().expect("liste").len(), 4);
    let (statut, corps) = appel(
        &r,
        "POST",
        &format!("{OFFRE}/brouillon/modele"),
        r#"{"modele_id":"suivi-salon"}"#,
    )
    .await;
    assert_eq!(statut, StatusCode::OK, "{}", String::from_utf8_lossy(&corps));
    let b = json(&corps)["brouillon"].clone();
    assert_eq!(b["genre"], "message");
    assert_eq!(b["objet"], "Data Engineer – F/H");
    assert!(b["lettre"]
        .as_str()
        .expect("message")
        .contains("[À compléter : le besoin du client"));
    let (statut, _) = appel(&r, "DELETE", "/api/messages-types/suivi-salon", "").await;
    assert_eq!(statut, StatusCode::OK);
    let (statut, _) = appel(&r, "DELETE", "/api/messages-types/suivi-salon", "").await;
    assert_eq!(statut, StatusCode::NOT_FOUND);
}
