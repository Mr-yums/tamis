//! Recherche web rejouée sur des réponses RÉELLES de Bright Data (essai réel du 14/12/2026,
//! anonymisées : identifiants de requête et de session retirés, aucune clé) servies par un simulateur.
//! - `serp-or-site-vide.json` : requête avec plusieurs `site:` reliés par OR → `organic: []` ;
//! - `serp-simple-goto.json` : requête simple → résultats dont 7 redirections Google opaques ;
//! - `indeed-liste.md` : page de recherche Indeed lue en Markdown (liens `/rc/clk?jk=…`) ;
//! - `apec-coquille.md` : annonce Apec lue sans navigateur = coquille du site, sans l'offre ;
//! - page 2 / réponse vide : 200 sans corps + `x-brd-error` (non facturée).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::Value;
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_domaine::{Fraicheur, Recherche};
use tamis_services::collecte::{ChoixSource, DemandeCollecte};
use tamis_services::reglages::{Plafonds, Secours};
use tamis_services::{Acteur, Application};

const CLE: &str = "cle-brightdata-de-test-1234";
const ZONE: &str = "mcp_unlocker";

fn reponse(nom: &str) -> String {
    let chemin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/reponses-reelles").join(nom);
    std::fs::read_to_string(chemin).expect("réponse réelle")
}

/// Ce que rend le simulateur, par étape.
#[derive(Clone, Copy)]
enum Scenario {
    /// SERP « OR de site: » vide, liste Indeed lue, annonces lues.
    OrVide,
    /// SERP simple avec redirections Google, dont une mène à une liste Indeed.
    Redirections,
    /// Tout rend 200 vide + `x-brd-error`.
    Vide,
    /// SERP lue puis clé refusée à la lecture de la liste.
    CleRefuseeEnRoute,
    /// Comme `OrVide`, mais chaque annonce lue est la coquille d'un site à script.
    Coquille,
}

fn vide() -> Response {
    let mut r = StatusCode::OK.into_response();
    r.headers_mut()
        .insert("x-brd-error", "redirect location was rejected".parse().expect("en-tête"));
    r
}

fn servir(scenario: Scenario, corps: &Value) -> Response {
    let url = corps["url"].as_str().unwrap_or_default();
    if matches!(scenario, Scenario::Vide) {
        return vide();
    }
    if url.starts_with("https://www.google.com/search") {
        let nom = match scenario {
            Scenario::Redirections => "serp-simple-goto.json",
            _ => "serp-or-site-vide.json",
        };
        return (StatusCode::OK, reponse(nom)).into_response();
    }
    if url.contains("/jobs?q=") || url.contains("-emplois.html") {
        if matches!(scenario, Scenario::CleRefuseeEnRoute) {
            return (StatusCode::UNAUTHORIZED, "Token expired").into_response();
        }
        return (StatusCode::OK, reponse("indeed-liste.md")).into_response();
    }
    if matches!(scenario, Scenario::Coquille) {
        return (StatusCode::OK, reponse("apec-coquille.md")).into_response();
    }
    let texte = "# Développeur Python\nPython, Django, PostgreSQL. CDI à Lyon. Postuler.";
    (StatusCode::OK, texte).into_response()
}

async fn simulateur(scenario: Scenario, appels: Arc<Mutex<Vec<Value>>>) -> String {
    let app = Router::new()
        .route(
            "/request",
            post(move |h: HeaderMap, Json(corps): Json<Value>| {
                let appels = appels.clone();
                async move {
                    let auth = h.get("authorization").and_then(|v| v.to_str().ok());
                    assert_eq!(auth, Some(format!("Bearer {CLE}").as_str()));
                    appels.lock().expect("verrou").push(corps.clone());
                    servir(scenario, &corps)
                }
            }),
        )
        // Redirection Google : seule la 1re (« Développeur informatique à Lyon ») est déballée.
        .route(
            "/goto",
            get(|q: axum::extract::RawQuery| async move {
                if q.0.unwrap_or_default().starts_with("url=CAESewHEIkXX") {
                    let mut r = StatusCode::FOUND.into_response();
                    let cible = "https://fr.indeed.com/q-developpeur-python-l-lyon-(69)-emplois.html";
                    r.headers_mut().insert("location", cible.parse().expect("en-tête"));
                    return r;
                }
                StatusCode::OK.into_response()
            }),
        );
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let adresse = format!("http://{}", ecouteur.local_addr().expect("adresse"));
    tokio::spawn(async move { axum::serve(ecouteur, app).await });
    adresse
}

async fn application(scenario: Scenario) -> (Application, Arc<Mutex<Vec<Value>>>) {
    let appels = Arc::default();
    let api = simulateur(scenario, Arc::clone(&appels)).await;
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let mut c = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    c.api_brightdata.clone_from(&api);
    c.google = api;
    let (app, _) = application_en_memoire(c, Secours::default(), 1.5).expect("app");
    let h = Acteur::Humain;
    app.reglages.enregistrer_brightdata(CLE, &h).await.expect("clé");
    app.reglages.changer_zone(ZONE, &h).await.expect("zone");
    let p = Plafonds {
        offres: 100,
        agent_usd: 0.0,
        credits_mois: 20,
        agent_sans_confirmation: false,
    };
    app.reglages.changer_plafonds(p, &h).await.expect("plafonds");
    (app, appels)
}

fn demande(nombre: u32) -> DemandeCollecte {
    DemandeCollecte {
        recherche: Some(Recherche {
            mots_cles: "développeur Python".into(),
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

async fn compteur(app: &Application) -> u64 {
    let etat = app.reglages.etat_credits().await.expect("crédits");
    etat["utilises_ce_mois"].as_u64().expect("nombre")
}

#[tokio::test]
async fn or_de_sites_vide_repli_sur_la_liste_indeed() {
    let (app, appels) = application(Scenario::OrVide).await;
    let r = app.collecte.collecter(demande(2), &Acteur::Humain).await.expect("collecte");
    assert_eq!(r.trouvees, 2, "{r:?}");
    // 1 recherche + 1 liste + 2 annonces ; rapport = compteur = requêtes parties.
    assert_eq!(r.credits, 4);
    assert_eq!(compteur(&app).await, 4);
    assert!(app.compteurs.compteur().await.expect("compteur").collecte_reelle);
    let appels = appels.lock().expect("verrou").clone();
    assert_eq!(appels.len(), 4);
    // Forme exacte du serveur MCP officiel pour la recherche, sans opérateur.
    let serp = &appels[0];
    assert_eq!(serp["zone"], ZONE);
    assert_eq!(serp["format"], "raw");
    assert_eq!(serp["data_format"], "parsed_light");
    let url = serp["url"].as_str().expect("url");
    assert!(url.contains("start=0") && url.contains("brd_json=1"), "{url}");
    assert!(!url.contains("site%3A") && !url.contains("+OR+"), "{url}");
    assert!(appels[1]["url"].as_str().expect("url").starts_with("https://fr.indeed.com/jobs?q="));
    let offres = app.tableau.lister(None).await.expect("offres");
    let ia = offres
        .iter()
        .find(|o| o.brute.url == "https://fr.indeed.com/viewjob?jk=ca98af07fed339b8")
        .expect("1re annonce de la liste, adresse stable");
    // L'intitulé vient de la PAGE lue (son titre `#`, ici celui du simulateur), pas du lien de la liste.
    assert_eq!(ia.brute.titre, "Développeur Python");
}

#[tokio::test]
async fn redirections_google_deballees_sans_credit() {
    let (app, appels) = application(Scenario::Redirections).await;
    let r = app.collecte.collecter(demande(1), &Acteur::Humain).await.expect("collecte");
    assert_eq!(r.trouvees, 1, "{r:?}");
    // 6 redirections non déballées + 2 pages de missions non reconnues = 8 hors annonces.
    assert_eq!(r.hors_annonces, 8, "{r:?}");
    assert_eq!(r.credits, 3);
    assert_eq!(compteur(&app).await, 3);
    let appels = appels.lock().expect("verrou").clone();
    let liste = appels[1]["url"].as_str().expect("url");
    assert_eq!(liste, "https://fr.indeed.com/q-developpeur-python-l-lyon-(69)-emplois.html");
}

#[tokio::test]
async fn reponse_vide_avec_x_brd_error_non_facturee() {
    let (app, appels) = application(Scenario::Vide).await;
    let e = app.collecte.collecter(demande(1), &Acteur::Humain).await.expect_err("rien lu");
    assert!(e.to_string().contains("redirect location was rejected"), "{e}");
    assert_eq!(appels.lock().expect("verrou").len(), 2, "recherche + liste Indeed tentées");
    assert_eq!(compteur(&app).await, 0, "crédits rendus");
    let historique = app.collectes().await.expect("historique");
    assert_eq!(historique[0].credits, 0);
}

#[tokio::test]
async fn interruption_en_route_compte_les_credits_deja_partis() {
    let (app, _) = application(Scenario::CleRefuseeEnRoute).await;
    let e = app.collecte.collecter(demande(1), &Acteur::Humain).await.expect_err("clé refusée");
    assert!(e.to_string().contains("Clé expirée"), "{e}");
    // La recherche est facturée ; la lecture refusée (401) est rendue.
    assert_eq!(compteur(&app).await, 1);
    let historique = app.collectes().await.expect("historique");
    assert_eq!(historique[0].credits, 1, "rapport = compteur");
    assert!(!historique[0].reussie);
}

#[tokio::test]
async fn coquille_de_site_jamais_rangee_comme_annonce() {
    let (app, _) = application(Scenario::Coquille).await;
    let e = app.collecte.collecter(demande(2), &Acteur::Humain).await.expect_err("aucune annonce");
    assert!(e.to_string().contains("sans le texte de l'annonce"), "{e}");
    assert_eq!(compteur(&app).await, 4, "pages livrées = facturées, comptées");
    assert!(app.tableau.lister(None).await.expect("offres").is_empty());
}
