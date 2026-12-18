//! Clé refusée par un Bright Data SIMULÉ, sur chaque route utilisée par Tamis (test de la clé,
//! recherche web, jeux de données, relevé de consommation) : clé expirée (401 « Token expired »),
//! clé invalide (401 autre), clé sans droit (403). Le motif de Bright Data est montré, jamais la clé.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::Router;
use tamis_adaptateurs::sources::compte::verifier_cle;
use tamis_adaptateurs::sources::consommation::releve;
use tamis_adaptateurs::sources::{RechercheWeb, ScraperBrightData};
use tamis_adaptateurs::Secret;
use tamis_domaine::{Fraicheur, Mode, Recherche};
use tamis_services::ports::{BudgetCredits, SourceOffres, StatutLecture};

const EXPIREE: &str = "cle-expiree-0123456789";
const SANS_DROIT: &str = "cle-sans-droit-0123456789";
const INVALIDE: &str = "cle-invalide-0123456789";

/// Refuse toujours, selon la clé reçue : c'est ce que fait Bright Data avant tout traitement.
async fn refuser(h: HeaderMap) -> impl IntoResponse {
    let cle = h
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if cle.ends_with(EXPIREE) {
        (StatusCode::UNAUTHORIZED, "Token expired".to_string())
    } else if cle.ends_with(SANS_DROIT) {
        (
            StatusCode::FORBIDDEN,
            r#"{"error":"Permission denied for this API key"}"#.to_string(),
        )
    } else {
        (StatusCode::UNAUTHORIZED, "Invalid token".to_string())
    }
}

async fn lancer() -> String {
    let app = Router::new()
        .route("/zone/get_active_zones", get(refuser))
        .route("/zone/cost", get(refuser))
        .route("/trials/free_tier", get(refuser))
        .route("/request", post(refuser))
        .route("/datasets/v3/trigger", post(refuser));
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let adresse = format!("http://{}", ecouteur.local_addr().expect("adresse"));
    tokio::spawn(async move { axum::serve(ecouteur, app).await });
    adresse
}

#[derive(Default)]
struct Budget(Mutex<u64>);

#[async_trait]
impl BudgetCredits for Budget {
    async fn reserver(&self, n: u64) -> Result<(), String> {
        *self.0.lock().map_err(|_| "verrou".to_string())? += n;
        Ok(())
    }
    async fn corriger(&self, reserves: u64, consommes: u64) -> Result<(), String> {
        let mut t = self.0.lock().map_err(|_| "verrou".to_string())?;
        *t = (*t + consommes).saturating_sub(reserves);
        Ok(())
    }
    async fn etat(&self) -> Result<(u64, u64), String> {
        Ok((*self.0.lock().map_err(|_| "verrou".to_string())?, 1000))
    }
}

fn recherche() -> Recherche {
    Recherche {
        mots_cles: "data engineer".into(),
        lieu: "Lyon".into(),
        pays: "FR".into(),
        nombre: 5,
        fraicheur: Fraicheur::Toutes,
        contrats: vec![],
        mode: Mode::Emploi,
    }
}

/// Tous les messages produits pour une clé, route par route.
async fn messages(api: &str, cle: &str) -> Vec<String> {
    let secret = Secret::new(cle);
    let test = verifier_cle(&secret, api, "tamis_unlocker").await;
    assert!(!test.reussie);
    let web = RechercheWeb::new(secret.clone(), "tamis_unlocker", api, Arc::new(Budget::default()))
        .avec_delai(Duration::from_secs(5))
        .collecter(Some(&recherche()))
        .await
        .expect_err("recherche web refusée");
    let jeu = ScraperBrightData::glassdoor(secret.clone(), api)
        .collecter(Some(&recherche()))
        .await
        .expect_err("jeu refusé");
    let r = releve(&secret, api, "tamis_unlocker", "2026-12-01", "2027-01-01").await;
    assert_eq!(r.zone.statut, StatutLecture::Refuse);
    assert_eq!(r.offre_gratuite.statut, StatutLecture::Refuse);
    let tous = vec![
        test.message,
        web.0,
        jeu.0,
        r.zone.message.unwrap_or_default(),
        r.offre_gratuite.message.unwrap_or_default(),
    ];
    for m in &tous {
        assert!(
            !m.contains("0123456789"),
            "la clé ne doit jamais apparaître : {m}"
        );
    }
    tous
}

#[tokio::test]
async fn cle_expiree_dit_quoi_faire_partout() {
    let api = lancer().await;
    for m in messages(&api, EXPIREE).await {
        assert!(m.contains("Clé expirée"), "{m}");
        assert!(m.contains("Account settings › API keys"), "{m}");
        assert!(m.contains("date d'expiration plus lointaine"), "{m}");
        assert!(m.contains("« Token expired »"), "{m}");
    }
}

#[tokio::test]
async fn cle_invalide_et_cle_sans_droit() {
    let api = lancer().await;
    for m in messages(&api, INVALIDE).await {
        assert!(
            m.contains("Clé invalide") && m.contains("« Invalid token »"),
            "{m}"
        );
    }
    let sans_droit = messages(&api, SANS_DROIT).await;
    let (facturation, autres) = sans_droit.split_last().expect("messages");
    for m in autres {
        assert!(m.contains("sans les droits nécessaires"), "{m}");
        assert!(m.contains("« Permission denied for this API key »"), "{m}");
    }
    assert!(facturation.contains("Admin ou Finance"), "{facturation}");
    assert!(facturation.contains("Permission denied"), "{facturation}");
}
