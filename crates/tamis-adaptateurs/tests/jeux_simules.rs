//! Jeux LinkedIn Jobs et Indeed contre un serveur Bright Data SIMULÉ (aucun appel réel) : corps envoyé
//! (format du catalogue officiel), lecture des enregistrements, annonces closes, crédits réservés puis
//! corrigés au nombre réellement livré.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tamis_adaptateurs::sources::jeux::{Indeed, JeuDonnees, Linkedin};
use tamis_adaptateurs::sources::ScraperBrightData;
use tamis_adaptateurs::Secret;
use tamis_domaine::{Fraicheur, Mode, Recherche};
use tamis_services::ports::{BudgetCredits, SourceOffres};

/// Budget en mémoire : total des crédits comptés.
#[derive(Default)]
struct Budget(Mutex<u64>);

#[async_trait]
impl BudgetCredits for Budget {
    async fn reserver(&self, n: u64) -> Result<(), String> {
        let mut t = self.0.lock().map_err(|_| "verrou".to_string())?;
        *t += n;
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

#[derive(Clone, Default)]
struct Vu {
    corps: Arc<Mutex<Option<Value>>>,
    requete: Arc<Mutex<Option<Value>>>,
}

async fn simulateur(enregistrements: Value) -> (String, Vu) {
    let vu = Vu::default();
    let app = Router::new()
        .route(
            "/datasets/v3/trigger",
            post(
                |State(v): State<Vu>, Query(q): Query<Value>, Json(corps): Json<Value>| async move {
                    *v.corps.lock().expect("verrou") = Some(corps);
                    *v.requete.lock().expect("verrou") = Some(q);
                    Json(json!({"snapshot_id": "sd_jeu"}))
                },
            ),
        )
        .route(
            "/datasets/v3/progress/sd_jeu",
            get(|| async { Json(json!({"status": "ready"})) }),
        )
        .route(
            "/datasets/v3/snapshot/sd_jeu",
            get(move |_h: HeaderMap| {
                let e = enregistrements.clone();
                async move { e.to_string() }
            }),
        )
        .with_state(vu.clone());
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let adresse = format!("http://{}", ecouteur.local_addr().expect("adresse"));
    tokio::spawn(async move { axum::serve(ecouteur, app).await });
    (adresse, vu)
}

fn recherche(mode: Mode) -> Recherche {
    Recherche {
        mots_cles: "data engineer".into(),
        lieu: "Lyon".into(),
        pays: "FR".into(),
        nombre: 5,
        fraicheur: Fraicheur::Toutes,
        contrats: vec![],
        mode,
    }
}

fn source(api: &str, jeu: Arc<dyn JeuDonnees>, id: &str, budget: Arc<Budget>) -> ScraperBrightData {
    ScraperBrightData::new(Secret::new("cle-de-test"), api, jeu, id)
        .avec_budget(budget)
        .avec_attente(Duration::from_secs(5), Duration::from_millis(10))
}

#[tokio::test]
async fn linkedin_corps_documente_et_credits_au_livre() {
    let (api, vu) = simulateur(json!([
        {"job_posting_id": "1", "job_title": "Data Engineer", "company_name": "A", "job_location": "Lyon",
         "job_summary": "Python, Airflow", "url": "https://fr.linkedin.com/jobs/view/1"},
        {"job_posting_id": "2", "job_title": "Data Engineer", "company_name": "B", "job_location": "Lyon",
         "job_summary": "SQL", "url": "https://fr.linkedin.com/jobs/view/2", "application_availability": false},
        {"error": "dead_page", "error_code": "dead_page"}
    ]))
    .await;
    let budget = Arc::new(Budget::default());
    let s = source(&api, Arc::new(Linkedin), "gd_lpfll7v5hcqtkxl6l", budget.clone());
    assert_eq!(s.credits_max(5), Some(5));
    assert!(!s.payante());
    let lot = s
        .collecter(Some(&recherche(Mode::Freelance)))
        .await
        .expect("collecte simulée");
    let corps = vu.corps.lock().expect("verrou").clone().expect("corps");
    assert_eq!(
        corps,
        json!({"input": [{"location": "Lyon", "keyword": "data engineer freelance", "country": "FR"}],
               "limit_per_input": 5})
    );
    let q = vu.requete.lock().expect("verrou").clone().expect("requête");
    assert_eq!(q["dataset_id"], "gd_lpfll7v5hcqtkxl6l");
    assert_eq!(q["discover_by"], "keyword");
    assert_eq!((lot.offres.len(), lot.closes, lot.illisibles.len()), (1, 1, 1));
    // 5 réservés, 3 livrés : 2 rendus.
    assert_eq!(lot.credits, 3);
    assert_eq!(budget.etat().await.expect("état").0, 3);
}

#[tokio::test]
async fn indeed_domaine_et_mots_cles() {
    let (api, vu) = simulateur(json!([
        {"jobid": "abc", "job_title": "Data Engineer", "company_name": "C", "location": "Lyon",
         "description_text": "Spark", "url": "https://fr.indeed.com/viewjob?jk=abc"}
    ]))
    .await;
    let budget = Arc::new(Budget::default());
    let lot = source(&api, Arc::new(Indeed), "gd_l4dx9j9sscpvs7no2", budget)
        .collecter(Some(&recherche(Mode::Emploi)))
        .await
        .expect("collecte simulée");
    let corps = vu.corps.lock().expect("verrou").clone().expect("corps");
    assert_eq!(
        corps["input"][0],
        json!({"country": "FR", "domain": "fr.indeed.com", "keyword_search": "data engineer", "location": "Lyon"})
    );
    assert_eq!(lot.offres[0].id(), "indeed-abc");
    assert_eq!(lot.offres[0].texte, "Spark");
}

#[tokio::test]
async fn declenchement_impossible_rend_les_credits() {
    let budget = Arc::new(Budget::default());
    let e = source(
        "http://127.0.0.1:9",
        Arc::new(Linkedin),
        "gd_lpfll7v5hcqtkxl6l",
        budget.clone(),
    )
    .collecter(Some(&recherche(Mode::Emploi)))
    .await
    .expect_err("injoignable");
    assert!(e.0.contains("déclenchement"), "{}", e.0);
    assert_eq!(budget.etat().await.expect("état").0, 0);
}
