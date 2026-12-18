//! Relevé réel de la consommation contre un serveur Bright Data SIMULÉ : période du mois (fin exclue),
//! champ absent = inconnu, clé sans droit de facturation, mémoire de 15 minutes, et confirmation exigée
//! quand une collecte peut dépasser les crédits gratuits restants.

use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_domaine::{Fraicheur, Mode, Recherche};
use tamis_services::collecte::{ChoixSource, DemandeCollecte};
use tamis_services::consommation::Consommation;
use tamis_services::ports::StatutLecture;
use tamis_services::reglages::Secours;
use tamis_services::{Acteur, Application, ErreurService};

#[derive(Clone, Default)]
struct Simu {
    appels: Arc<AtomicU32>,
    periode: Arc<Mutex<Option<Value>>>,
    refuser_facturation: bool,
    restants: u64,
}

async fn lancer(simu: Simu) -> String {
    let app = Router::new()
        .route(
            "/zone/cost",
            get(|State(s): State<Simu>, Query(q): Query<Value>| async move {
                s.appels.fetch_add(1, Ordering::SeqCst);
                *s.periode.lock().expect("verrou") = Some(q);
                // Pas de « custom.reqs_serp » : nombre de requêtes inconnu.
                Json(json!({"c_123": {"bw": 1000, "cost": 0}}))
            }),
        )
        .route(
            "/trials/free_tier",
            get(|State(s): State<Simu>| async move {
                if s.refuser_facturation {
                    return (StatusCode::FORBIDDEN, Json(json!({})));
                }
                (
                    StatusCode::OK,
                    Json(json!({"is_enabled": true, "included_credits": 5000,
                        "used_credits": 5000 - s.restants, "left_credits": s.restants})),
                )
            }),
        )
        .with_state(simu);
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let adresse = format!("http://{}", ecouteur.local_addr().expect("adresse"));
    tokio::spawn(async move { axum::serve(ecouteur, app).await });
    adresse
}

fn application(api: &str) -> Application {
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let mut c = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    c.api_brightdata = api.into();
    let secours = Secours {
        brightdata_cle: Some(tamis_adaptateurs::Secret::new("cle-de-test-0123456789")),
        ..Secours::default()
    };
    application_en_memoire(c, secours, 1.5).expect("application").0
}

#[tokio::test]
async fn releve_du_mois_garde_quinze_minutes() {
    let simu = Simu {
        restants: 4200,
        ..Simu::default()
    };
    let api = lancer(simu.clone()).await;
    let app = application(&api);
    app.reglages
        .changer_zone("tamis_unlocker", &Acteur::Humain)
        .await
        .expect("zone");
    // 14/12/2026 12:00 UTC, puis 10 minutes, puis 16 minutes plus tard.
    let horloge = Arc::new(AtomicI64::new(1_797_249_600));
    let h = horloge.clone();
    let conso = Consommation::avec_horloge(app.reglages.clone(), Arc::new(move || h.load(Ordering::SeqCst)));
    let e = conso.lire().await.expect("relevé");
    assert_eq!((e.du.as_str(), e.au_exclu.as_str()), ("2026-12-01", "2027-01-01"));
    let p = simu.periode.lock().expect("verrou").clone().expect("période");
    assert_eq!(
        p,
        json!({"zone": "tamis_unlocker", "from": "2026-12-01", "to": "2027-01-01"})
    );
    assert_eq!(e.reel.zone.statut, StatutLecture::Ok);
    assert_eq!(e.reel.zone.requetes, None, "champ absent = inconnu, jamais 0");
    assert_eq!(e.reel.zone.cout_usd, Some(0.0));
    assert_eq!(e.reel.offre_gratuite.restantes, Some(4200));
    assert!(!e.depuis_cache);
    horloge.fetch_add(600, Ordering::SeqCst);
    assert!(conso.lire().await.expect("relevé").depuis_cache);
    assert_eq!(simu.appels.load(Ordering::SeqCst), 1);
    horloge.fetch_add(400, Ordering::SeqCst);
    assert!(!conso.lire().await.expect("relevé").depuis_cache);
    assert_eq!(simu.appels.load(Ordering::SeqCst), 2);
    assert_eq!(conso.restants_connus(), Some(4200));
}

#[tokio::test]
async fn cle_sans_droit_de_facturation_dit_inconnu() {
    let api = lancer(Simu {
        refuser_facturation: true,
        ..Simu::default()
    })
    .await;
    let app = application(&api);
    let e = app.consommation.lire().await.expect("relevé");
    assert_eq!(e.reel.offre_gratuite.statut, StatutLecture::Refuse);
    assert_eq!(e.reel.offre_gratuite.restantes, None);
    assert!(e
        .reel
        .offre_gratuite
        .message
        .as_deref()
        .unwrap_or_default()
        .contains("Admin ou Finance"));
    // Pas de zone réglée : rien demandé pour la zone.
    assert_eq!(e.reel.zone.statut, StatutLecture::NonConnecte);
}

/// GARDE — ne pas supprimer : protège le plafond de crédits. Voir AGENTS.md.
#[tokio::test]
async fn garde_depassement_des_credits_gratuits_a_confirmer() {
    let api = lancer(Simu {
        restants: 3,
        ..Simu::default()
    })
    .await;
    let app = application(&api);
    app.consommation.lire().await.expect("relevé");
    let recherche = Recherche {
        mots_cles: "data".into(),
        lieu: "Lyon".into(),
        pays: "FR".into(),
        nombre: 10,
        fraicheur: Fraicheur::Toutes,
        contrats: vec![],
        mode: Mode::Emploi,
    };
    let demande = DemandeCollecte {
        recherche: Some(recherche),
        sources: vec![ChoixSource::Linkedin],
        ..DemandeCollecte::default()
    };
    let e = app
        .collecte
        .collecter(demande, &Acteur::Humain)
        .await
        .expect_err("confirmation");
    assert!(
        matches!(&e, ErreurService::ConfirmationRequise(m) if m.contains("3 crédits gratuits restants")),
        "{e}"
    );
}
