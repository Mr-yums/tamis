//! Dépôt d'un brouillon contre le faux serveur IMAP (aucun vrai compte).

use base64::Engine;
use tamis_adaptateurs::boites::faux_imap::{FauxImap, DOSSIER};
use tamis_adaptateurs::boites::{BoiteImap, ConfigImap};
use tamis_adaptateurs::Secret;
use tamis_services::ports::{Boite, MessageBrouillon};
use tokio::net::TcpListener;

async fn serveur() -> (u16, tamis_adaptateurs::boites::faux_imap::Recus) {
    let ecouteur = TcpListener::bind("127.0.0.1:0").await.expect("port libre");
    let port = ecouteur.local_addr().expect("adresse").port();
    let faux = FauxImap::new("ines@example.com", "abcd efgh ijkl mnop");
    let recus = faux.recus();
    tokio::spawn(faux.servir(ecouteur));
    (port, recus)
}

fn boite(port: u16, mot_de_passe: &str) -> BoiteImap {
    BoiteImap::new(ConfigImap {
        serveur: "127.0.0.1".into(),
        port,
        adresse: "ines@example.com".into(),
        mot_de_passe: Secret::new(mot_de_passe),
        chiffrement: false,
    })
}

fn message() -> MessageBrouillon {
    MessageBrouillon {
        destinataire: Some("rh@example.com".into()),
        objet: "Candidature — Data Engineer".into(),
        corps: "Bonjour,\nVous cherchez quelqu'un pour fiabiliser vos pipelines.".into(),
        piece_jointe: Some(("CV-Ines.md".into(), "# Inès Garnier".into())),
    }
}

#[tokio::test]
async fn brouillon_depose_dans_le_dossier_brouillons() {
    let (port, recus) = serveur().await;
    let depot = boite(port, "abcd efgh ijkl mnop")
        .deposer_brouillon(&message())
        .await
        .expect("dépôt accepté");
    assert_eq!(depot.dossier, DOSSIER);
    let recus = recus.lock().expect("verrou").clone();
    assert_eq!(recus.len(), 1);
    assert_eq!(recus[0].0, DOSSIER);
    let corps = base64::engine::general_purpose::STANDARD
        .encode("Bonjour,\nVous cherchez quelqu'un pour fiabiliser vos pipelines.");
    assert!(recus[0].1.replace("\r\n", "").contains(&corps));
    assert!(recus[0].1.contains("To: <rh@example.com>"));
}

#[tokio::test]
async fn mauvais_mot_de_passe_refuse_sans_le_reveler() {
    let (port, recus) = serveur().await;
    let erreur = boite(port, "faux-secret-123")
        .deposer_brouillon(&message())
        .await
        .expect_err("doit être refusé");
    assert!(!erreur.to_string().contains("faux-secret-123"));
    assert!(erreur.to_string().contains("mot de passe d'application"));
    assert!(recus.lock().expect("verrou").is_empty());
}

#[tokio::test]
async fn clair_refuse_hors_machine_locale() {
    let b = BoiteImap::new(ConfigImap {
        serveur: "imap.example.com".into(),
        port: 1,
        adresse: "a@example.com".into(),
        mot_de_passe: Secret::new("x"),
        chiffrement: false,
    });
    assert!(b.reelle());
    // La connexion échoue avant (hôte fictif) ou le clair est refusé : jamais de dépôt.
    assert!(b.deposer_brouillon(&message()).await.is_err());
}

#[tokio::test]
async fn test_de_connexion_login_logout_sans_rien_deposer() {
    let (port, recus) = serveur().await;
    boite(port, "abcd efgh ijkl mnop")
        .verifier()
        .await
        .expect("identifiants acceptés");
    let erreur = boite(port, "faux-secret-456")
        .verifier()
        .await
        .expect_err("refus");
    assert!(!erreur.to_string().contains("faux-secret-456"));
    assert!(
        recus.lock().expect("verrou").is_empty(),
        "un test ne dépose jamais rien"
    );
}

#[tokio::test]
async fn serveur_muet_en_tls_ne_fige_pas_le_depot() {
    // Accepte la connexion TCP puis ne dit plus rien : la poignée de main TLS attendrait sans fin.
    let ecouteur = TcpListener::bind("127.0.0.1:0").await.expect("port libre");
    let port = ecouteur.local_addr().expect("adresse").port();
    tokio::spawn(async move {
        let mut gardees = Vec::new();
        while let Ok((flux, _)) = ecouteur.accept().await {
            gardees.push(flux);
        }
    });
    let boite = BoiteImap::new(ConfigImap {
        serveur: "127.0.0.1".into(),
        port,
        adresse: "ines@example.com".into(),
        mot_de_passe: Secret::new("abcd efgh ijkl mnop"),
        chiffrement: true,
    })
    .avec_delai(std::time::Duration::from_millis(400));
    let debut = std::time::Instant::now();
    let erreur = boite.deposer_brouillon(&message()).await.expect_err("délai");
    assert!(debut.elapsed() < std::time::Duration::from_secs(5));
    assert!(erreur.0.contains("délai"), "{}", erreur.0);
}
