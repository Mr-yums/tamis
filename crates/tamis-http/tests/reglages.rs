//! Écran Réglages côté HTTP : garde renforcée (POST, en-tête dédié, origine locale) et AUCUN secret
//! dans les réponses ni dans les journaux, y compris au niveau TRACE. Test Gmail contre le faux IMAP.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tamis_adaptateurs::boites::faux_imap::FauxImap;
use tamis_adaptateurs::connecteurs::{ConnecteursReels, ServeurImap};
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_services::reglages::Secours;
use tower::ServiceExt;

const CLE: &str = "cle-brightdata-ultra-secrete-9c1d";
const MDP: &str = "demo-demo-demo-demo";

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl Write for Capture {
    fn write(&mut self, octets: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .map_err(|_| std::io::Error::other("verrou"))?
            .extend_from_slice(octets);
        Ok(octets.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

async fn routeur() -> axum::Router {
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let port = ecouteur.local_addr().expect("adresse").port();
    tokio::spawn(FauxImap::new("demo@example.com", MDP).servir(ecouteur));
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let mut c = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    c.boite_imposee = None;
    c.api_brightdata = "http://127.0.0.1:9".into();
    c.imap = ServeurImap {
        hote: "127.0.0.1".into(),
        port,
        chiffrement: false,
    };
    let (app, _) = application_en_memoire(c, Secours::default(), 1.5).expect("application");
    tamis_http::routeur(app)
}

fn requete(chemin: &str, corps: &str) -> Request<Body> {
    Request::post(chemin)
        .header("host", "127.0.0.1:8890")
        .header("origin", "http://127.0.0.1:8890")
        .header("x-tamis-reglages", "1")
        .header("content-type", "application/json")
        .body(Body::from(corps.to_string()))
        .expect("requête")
}

async fn envoyer(r: &axum::Router, req: Request<Body>) -> (StatusCode, String) {
    let rep = r.clone().oneshot(req).await.expect("réponse");
    let statut = rep.status();
    let octets = axum::body::to_bytes(rep.into_body(), 1 << 20)
        .await
        .expect("corps");
    (statut, String::from_utf8_lossy(&octets).into_owned())
}

#[tokio::test]
async fn garde_des_reglages() {
    let r = routeur().await;
    let get = Request::get("/api/reglages").body(Body::empty()).expect("req");
    assert_eq!(envoyer(&r, get).await.0, StatusCode::METHOD_NOT_ALLOWED);
    let sans_entete = Request::post("/api/reglages")
        .header("host", "127.0.0.1:8890")
        .header("origin", "http://127.0.0.1:8890")
        .header("x-tamis", "1")
        .body(Body::empty())
        .expect("req");
    assert_eq!(envoyer(&r, sans_entete).await.0, StatusCode::FORBIDDEN);
    let sans_origine = Request::post("/api/reglages")
        .header("host", "127.0.0.1:8890")
        .header("x-tamis-reglages", "1")
        .body(Body::empty())
        .expect("req");
    assert_eq!(envoyer(&r, sans_origine).await.0, StatusCode::FORBIDDEN);
    let etrangere = Request::post("/api/reglages")
        .header("host", "tamis.example.com")
        .header("origin", "http://tamis.example.com")
        .header("x-tamis-reglages", "1")
        .body(Body::empty())
        .expect("req");
    assert_eq!(envoyer(&r, etrangere).await.0, StatusCode::FORBIDDEN);
    assert_eq!(
        envoyer(&r, requete("/api/reglages", "{}")).await.0,
        StatusCode::OK
    );
}

/// GARDE — ne pas supprimer : protège le chiffrement des secrets. Voir AGENTS.md.
#[tokio::test]
async fn garde_aucun_secret_dans_les_reponses_ni_les_journaux() {
    let capture = Capture::default();
    let ecrivain = capture.clone();
    let abonne = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || ecrivain.clone())
        .finish();
    let _garde = tracing::subscriber::set_default(abonne);
    let r = routeur().await;
    let mut reponses = String::new();
    let etapes = [
        ("/api/reglages/brightdata", format!(r#"{{"cle":"{CLE}"}}"#)),
        ("/api/reglages/brightdata/tester", "{}".into()),
        (
            "/api/reglages/brightdata/tester",
            format!(r#"{{"cle":"{CLE}x"}}"#),
        ),
        (
            "/api/reglages/gmail/tester",
            format!(r#"{{"adresse":"demo@example.com","mot_de_passe":"{MDP}"}}"#),
        ),
        (
            "/api/reglages/gmail",
            format!(r#"{{"adresse":"demo@example.com","mot_de_passe":"{MDP}"}}"#),
        ),
        ("/api/reglages/gmail/tester", "{}".into()),
        (
            "/api/reglages/gmail/tester",
            r#"{"mot_de_passe":"mauvais-secret-42"}"#.into(),
        ),
        ("/api/reglages/brightdata", r#"{"cle":"trop court"}"#.into()),
        ("/api/reglages", "{}".into()),
    ];
    for (chemin, corps) in &etapes {
        let (statut, texte) = envoyer(&r, requete(chemin, corps)).await;
        assert!(statut != StatusCode::INTERNAL_SERVER_ERROR, "{chemin} : {texte}");
        reponses.push_str(&texte);
    }
    let get_etat = Request::get("/api/etat").body(Body::empty()).expect("req");
    reponses.push_str(&envoyer(&r, get_etat).await.1);
    let journal = Request::get("/api/journal").body(Body::empty()).expect("req");
    reponses.push_str(&envoyer(&r, journal).await.1);
    assert!(reponses.contains("•••• 9c1d"), "{reponses}");
    assert!(reponses.contains("Connexion réussie"), "{reponses}");
    assert!(
        reponses.contains(r#""configuration":{"brightdata":true,"gmail":true,"recherche_web":false}"#),
        "{reponses}"
    );
    let journaux = String::from_utf8_lossy(&capture.0.lock().expect("verrou")).into_owned();
    assert!(
        journaux.contains("test de connexion Gmail"),
        "capture des journaux inopérante"
    );
    for secret in [CLE, MDP, "mauvais-secret-42"] {
        assert!(!reponses.contains(secret), "secret dans une réponse");
        assert!(!journaux.contains(secret), "secret dans les journaux");
    }
}
