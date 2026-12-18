//! Robustesse face aux pannes et aux doubles clics : serveur Bright Data muet (délai), deux collectes
//! lancées en même temps. Serveurs SIMULÉS uniquement : aucun appel payant.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_adaptateurs::sources::ScraperBrightData;
use tamis_adaptateurs::Secret;
use tamis_domaine::{Fraicheur, Recherche};
use tamis_services::collecte::{ChoixSource, DemandeCollecte};
use tamis_services::ports::SourceOffres;
use tamis_services::reglages::Secours;
use tamis_services::{Acteur, ErreurService};

async fn servir(app: Router) -> String {
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let adresse = format!("http://{}", ecouteur.local_addr().expect("adresse"));
    tokio::spawn(async move { axum::serve(ecouteur, app).await });
    adresse
}

fn recherche() -> Recherche {
    Recherche {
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
async fn brightdata_muet_abandonne_au_lieu_de_bloquer() {
    let api = servir(Router::new().route(
        "/datasets/v3/trigger",
        post(|| async {
            tokio::time::sleep(Duration::from_secs(3600)).await;
            Json(json!({}))
        }),
    ))
    .await;
    let source =
        ScraperBrightData::glassdoor(Secret::new("cle-de-test"), &api).avec_delai(Duration::from_millis(300));
    let debut = Instant::now();
    let erreur = source.collecter(Some(&recherche())).await.expect_err("délai");
    assert!(debut.elapsed() < Duration::from_secs(5));
    assert!(erreur.0.contains("pas répondu à temps"), "{}", erreur.0);
}

#[tokio::test]
async fn panne_apres_declenchement_dit_que_la_collecte_peut_etre_facturee() {
    let api = servir(
        Router::new()
            .route(
                "/datasets/v3/trigger",
                post(|| async { Json(json!({"snapshot_id": "sd_paye"})) }),
            )
            .route(
                "/datasets/v3/progress/sd_paye",
                get(|| async { (axum::http::StatusCode::BAD_GATEWAY, "panne") }),
            ),
    )
    .await;
    let source = ScraperBrightData::glassdoor(Secret::new("cle-de-test"), &api)
        .avec_attente(Duration::from_secs(2), Duration::from_millis(10));
    let erreur = source.collecter(Some(&recherche())).await.expect_err("panne");
    assert!(
        erreur.0.contains("sd_paye") && erreur.0.contains("facturée"),
        "{}",
        erreur.0
    );
}

#[tokio::test]
async fn deux_collectes_simultanees_la_seconde_est_refusee() {
    // Déclenchement lent (1 s) puis échec : assez long pour qu'une seconde demande arrive pendant.
    let api = servir(Router::new().route(
        "/datasets/v3/trigger",
        post(|| async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            (axum::http::StatusCode::BAD_GATEWAY, Json(json!({})))
        }),
    ))
    .await;
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let mut c = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    c.api_brightdata = api;
    let (app, _) = application_en_memoire(c, Secours::default(), 1.5).expect("app");
    app.reglages
        .enregistrer_brightdata("cle-brightdata-de-test-1234", &Acteur::Humain)
        .await
        .expect("clé");
    let demande = DemandeCollecte {
        recherche: Some(recherche()),
        source: ChoixSource::Brightdata,
        confirmer_cout: true,
        recherche_id: None,
        sources: vec![],
    };
    let premiere = {
        let (app, d) = (app.clone(), demande.clone());
        tokio::spawn(async move { app.collecte.collecter(d, &Acteur::Humain).await })
    };
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(app.collecte.en_cours());
    let seconde = app.collecte.collecter(demande.clone(), &Acteur::Humain).await;
    assert!(
        matches!(&seconde, Err(ErreurService::Refus(m)) if m.contains("déjà en cours")),
        "{seconde:?}"
    );
    let _ = premiere.await.expect("tâche");
    assert!(!app.collecte.en_cours(), "verrou libéré après un échec");
}

#[tokio::test]
async fn recherches_illisibles_ne_sont_jamais_ecrasees() {
    use tamis_services::ports::DepotReglages;
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let c = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    let (app, depot) = application_en_memoire(c, Secours::default(), 1.5).expect("app");
    let abime = json!({"pas": "une liste"});
    depot.ecrire_valeur("recherches", &abime).await.expect("écrit");
    assert!(matches!(
        app.recherches.lister().await,
        Err(ErreurService::Stockage(_))
    ));
    let r = recherche().valider(100).expect("valide");
    assert!(app.recherches.enregistrer("Data Lyon", r).await.is_err());
    assert_eq!(depot.valeur("recherches").await.expect("lu"), Some(abime));
}
