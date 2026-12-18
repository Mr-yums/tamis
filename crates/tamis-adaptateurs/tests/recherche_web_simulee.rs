//! Collecte gratuite (recherche web) contre un Bright Data SIMULÉ : aucun appel réel, aucun crédit.
//! Vérifie le format des requêtes, le tri annonce / liste, l'annonce close, la lecture ratée, le
//! compteur de crédits et son plafond.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_domaine::{Fraicheur, Recherche};
use tamis_services::collecte::{ChoixSource, DemandeCollecte};
use tamis_services::reglages::{Plafonds, Secours};
use tamis_services::{Acteur, Application, ErreurService};

const ZONE: &str = "tamis_unlocker";

fn resultats() -> Value {
    json!({"organic": [
        {"link": "https://fr.indeed.com/viewjob?jk=a1", "title": "Data Engineer H/F - Ciril - Lyon | Indeed.com"},
        {"link": "https://fr.indeed.com/jobs?q=data&l=Lyon", "title": "245 offres Data Lyon | Indeed"},
        {"link": "/url?q=https://www.welcometothejungle.com/fr/companies/smile/jobs/data-engineer_lyon&sa=U",
         "title": "Data Engineer - Smile - Welcome to the Jungle"},
        {"link": "https://blog.exemple.fr/devenir-data-engineer", "title": "Devenir data engineer"},
        {"link": "https://www.hellowork.com/fr-fr/emplois/58123456.html", "title": "Ingénieur data - Acme - Lyon"},
        {"link": "https://carrieres.exemple.fr/offres/data-lyon", "title": "Data analyst - Exemple - Lyon"},
        {"link": "https://fr.indeed.com/viewjob?jk=a1", "title": "doublon"}
    ]})
}

fn page(url: &str) -> (StatusCode, String) {
    if url.contains("jk=a1") {
        (
            StatusCode::OK,
            "# Data Engineer\nNous cherchons un data engineer Python, Airflow, PostgreSQL. CDI à Lyon."
                .into(),
        )
    } else if url.contains("smile") {
        (
            StatusCode::OK,
            "Désolé, cette offre n'est plus disponible.".into(),
        )
    } else if url.contains("hellowork") {
        (StatusCode::BAD_GATEWAY, String::new())
    } else {
        (
            StatusCode::OK,
            "Data analyst : SQL, Python, tableaux de bord.".into(),
        )
    }
}

async fn simulateur(appels: Arc<Mutex<Vec<Value>>>) -> String {
    let app = Router::new().route(
        "/request",
        post(move |h: HeaderMap, Json(corps): Json<Value>| {
            let appels = appels.clone();
            async move {
                if h.get("authorization").and_then(|v| v.to_str().ok())
                    != Some("Bearer cle-brightdata-de-test-1234")
                {
                    return (StatusCode::UNAUTHORIZED, String::new());
                }
                appels.lock().expect("verrou").push(corps.clone());
                if corps["zone"] != ZONE {
                    return (StatusCode::BAD_REQUEST, "zone not found".into());
                }
                let url = corps["url"].as_str().unwrap_or_default().to_string();
                if url.starts_with("https://www.google.com/search") {
                    assert!(url.contains("brd_json=1"));
                    assert_eq!(corps["data_format"], "parsed_light");
                    if url.contains("start=0") {
                        return (StatusCode::OK, resultats().to_string());
                    }
                    return (StatusCode::OK, json!({"organic": []}).to_string());
                }
                assert_eq!(corps["data_format"], "markdown");
                page(&url)
            }
        }),
    );
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let adresse = format!("http://{}", ecouteur.local_addr().expect("adresse"));
    tokio::spawn(async move { axum::serve(ecouteur, app).await });
    adresse
}

async fn application(api: String, zone: &str, credits: u32) -> Application {
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let mut c = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    c.api_brightdata = api;
    let (app, _) = application_en_memoire(c, Secours::default(), 1.5).expect("app");
    let h = Acteur::Humain;
    app.reglages
        .enregistrer_brightdata("cle-brightdata-de-test-1234", &h)
        .await
        .expect("clé");
    app.reglages.changer_zone(zone, &h).await.expect("zone");
    let p = Plafonds {
        offres: 100,
        agent_usd: 0.0,
        credits_mois: credits,
        agent_sans_confirmation: false,
    };
    app.reglages.changer_plafonds(p, &h).await.expect("plafonds");
    app
}

fn demande(nombre: u32) -> DemandeCollecte {
    DemandeCollecte {
        recherche: Some(Recherche {
            mots_cles: "data engineer".into(),
            lieu: "Lyon".into(),
            pays: "FR".into(),
            nombre,
            fraicheur: Fraicheur::Toutes,
            contrats: vec![],
            mode: tamis_domaine::Mode::Emploi,
        }),
        source: ChoixSource::Web,
        confirmer_cout: false,
        recherche_id: None,
        sources: vec![],
    }
}

#[tokio::test]
async fn annonces_lues_listes_ecartees_crédits_comptes() {
    let appels = Arc::default();
    let app = application(simulateur(Arc::clone(&appels)).await, ZONE, 100).await;
    let estimation = app
        .collecte
        .estimer(demande(10).recherche.as_ref(), &[ChoixSource::Web])
        .await
        .expect("estimation");
    assert!(!estimation.payante);
    assert_eq!(estimation.credits_max, Some(12));
    assert!(estimation.phrase.contains("crédits gratuits"));
    let r = app
        .collecte
        .collecter(demande(10), &Acteur::Humain)
        .await
        .expect("collecte");
    // 4 annonces (indeed, wttj, hellowork, carrières) ; la liste indeed est lue (sans lien d'annonce) ;
    // le blog = 1 hors annonce ; doublon ignoré.
    assert_eq!(r.hors_annonces, 1, "{r:?}");
    assert_eq!(r.closes, 1, "annonce expirée signalée");
    assert_eq!(r.sans_texte, 1, "lecture ratée = offre refusée visiblement");
    assert_eq!(r.trouvees, 2);
    assert_eq!(r.cout_estime_usd, 0.0);
    // 1 recherche + 1 liste + 4 lectures ; la lecture en 502 n'est pas facturée : crédit rendu.
    assert_eq!(r.credits, 5);
    assert_eq!(appels.lock().expect("verrou").len(), 6);
    assert!(
        r.bilan.contains("résultat sans annonce ignoré") && r.bilan.contains("annonce close"),
        "{}",
        r.bilan
    );
    let etat = app.reglages.etat_credits().await.expect("crédits");
    assert_eq!(etat["utilises_ce_mois"], 5);
    let offres = app.tableau.lister(None).await.expect("offres");
    let ciril = offres
        .iter()
        .find(|o| o.brute.entreprise == "Ciril")
        .expect("offre lue");
    // Intitulé de la page lue (titre `#`), l'entreprise du résultat Google faute de mieux.
    assert_eq!(ciril.brute.titre, "Data Engineer");
    assert!(ciril.brute.texte.contains("Airflow"));
}

/// GARDE — ne pas supprimer : protège le plafond de crédits. Voir AGENTS.md.
#[tokio::test]
async fn garde_plafond_de_credits_refuse_avant_tout_appel() {
    let appels = Arc::default();
    let app = application(simulateur(Arc::clone(&appels)).await, ZONE, 5).await;
    let refus = app.collecte.collecter(demande(10), &Acteur::Humain).await;
    assert!(
        matches!(&refus, Err(ErreurService::Refus(m)) if m.contains("crédits")),
        "{refus:?}"
    );
    assert!(appels.lock().expect("verrou").is_empty(), "aucune requête partie");
}

#[tokio::test]
async fn zone_inconnue_dite_clairement() {
    let appels = Arc::default();
    let app = application(simulateur(Arc::clone(&appels)).await, "zone_absente", 100).await;
    let e = app
        .collecte
        .collecter(demande(5), &Acteur::Humain)
        .await
        .expect_err("zone refusée");
    assert!(e.to_string().contains("zone_absente"), "{e}");
}
