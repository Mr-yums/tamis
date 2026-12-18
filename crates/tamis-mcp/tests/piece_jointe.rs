//! CV joint par RÉFÉRENCE de fichier : `piece_jointe_cv` écrit le PDF dans le dossier des exports et rend
//! chemin, SHA-256 exact et la référence `sha256:<hex>:<chemin>` (plus de base64 à recopier).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_adaptateurs::exports::DossierExports;
use tamis_mcp::ServeurMcp;
use tamis_services::collecte::DemandeCollecte;
use tamis_services::reglages::Secours;
use tamis_services::Acteur;

const OFFRE: &str = "glassdoor-1010345803504";

async fn serveur(exports: Option<DossierExports>) -> ServeurMcp {
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let (mut app, _) = application_en_memoire(
        ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json")),
        Secours::default(),
        1.5,
    )
    .expect("application");
    if let Some(e) = exports {
        app = app.avec_exports(Arc::new(e));
    }
    let cv = std::fs::read_to_string(exemples.join("cv-ines-garnier.md")).expect("CV");
    app.profils.importer_cv(&cv, &Acteur::Humain).await.expect("import");
    app.collecte
        .collecter(DemandeCollecte::default(), &Acteur::Systeme)
        .await
        .expect("collecte");
    let s = ServeurMcp::new(app);
    let (erreur, texte) = appel(&s, "enregistrer_brouillon", json!({
        "offre_id": OFFRE,
        "objet": "Candidature — Data Engineer",
        "lettre": "Madame, Monsieur,\n\nCiril GROUP cherche un profil capable d’intervenir sur toute la chaîne de valeur de la donnée. Chez Lumen Analytics, j'ai conçu 40 pipelines de données Airflow.\n\nInès Garnier",
        "cv_adapte": "# Inès Garnier\nData Engineer — Lumen Analytics, Lyon",
        "citations_offre": ["nous recherchons un profil capable d’intervenir sur toute la chaîne de valeur de la donnée"],
        "appuis": [{"phrase": "j'ai conçu 40 pipelines de données Airflow",
                    "citation_cv": "Conception et maintenance de 40 pipelines de données Airflow"}]
    }))
    .await;
    assert!(!erreur, "{texte}");
    s
}

async fn appel(s: &ServeurMcp, outil: &str, args: Value) -> (bool, String) {
    let r = s
        .traiter(json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": outil, "arguments": args}}))
        .await
        .expect("réponse");
    let erreur = r["result"]["isError"].as_bool().expect("isError");
    (erreur, r["result"]["content"][0]["text"].as_str().expect("texte").to_string())
}

fn hex(octets: &[u8]) -> String {
    Sha256::digest(octets).iter().map(|o| format!("{o:02x}")).collect()
}

#[tokio::test]
async fn cv_exporte_par_reference_sha256_exact_pdf_valide() {
    let dossier = tempfile::tempdir().expect("dossier");
    let s = serveur(Some(DossierExports::new(dossier.path().join("exports"), None))).await;
    let (erreur, texte) = appel(&s, "piece_jointe_cv", json!({"offre_id": OFFRE})).await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert!(v.get("contenu_base64").is_none(), "plus de base64 par défaut");
    let chemin = v["chemin"].as_str().expect("chemin");
    assert!(Path::new(chemin).is_absolute(), "{chemin}");
    assert!(chemin.ends_with("/glassdoor-1010345803504/CV-Inès-Garnier.pdf"), "{chemin}");
    let octets = std::fs::read(chemin).expect("fichier lisible");
    assert!(octets.starts_with(b"%PDF-1."), "en-tête PDF");
    assert!(String::from_utf8_lossy(&octets).trim_end().ends_with("%%EOF"), "fin PDF");
    let sha = v["sha256"].as_str().expect("sha256");
    assert_eq!(sha, hex(&octets));
    assert_eq!(sha.len(), 64);
    assert!(sha.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
    assert_eq!(v["taille_octets"].as_u64(), Some(octets.len() as u64));
    let reference = format!("sha256:{sha}:{chemin}");
    assert_eq!(v["reference"], reference);
    assert_eq!(v["piece_jointe"]["content"], reference);
    assert_eq!(v["piece_jointe"]["filename"], "CV-Inès-Garnier.pdf");
    assert_eq!(v["piece_jointe"]["mimeType"], "application/pdf");
    let consigne = v["consigne"].as_str().expect("consigne");
    assert!(consigne.contains("Ne tape jamais") && consigne.contains("exige un destinataire"), "{consigne}");
    // Le paquet Gmail pointe vers la référence, plus vers le base64.
    let (_, paquet) = appel(&s, "preparer_brouillon_gmail", json!({"offre_id": OFFRE})).await;
    assert!(paquet.contains("sha256:<empreinte>:<chemin>") && paquet.contains("Ne recopie jamais de base64"));
}

#[tokio::test]
async fn chemin_hote_rendu_en_docker() {
    let dossier = tempfile::tempdir().expect("dossier");
    let e = DossierExports::new(dossier.path().to_path_buf(), Some(PathBuf::from("/srv/abonne/tamis/exports")));
    let s = serveur(Some(e)).await;
    let (erreur, texte) = appel(&s, "piece_jointe_cv", json!({"offre_id": OFFRE})).await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert_eq!(v["chemin"], "/srv/abonne/tamis/exports/glassdoor-1010345803504/CV-Inès-Garnier.pdf");
    assert!(dossier.path().join("glassdoor-1010345803504/CV-Inès-Garnier.pdf").is_file());
}

#[tokio::test]
async fn vieux_exports_nettoyes_recents_gardes() {
    let dossier = tempfile::tempdir().expect("dossier");
    let vieux = dossier.path().join("ancienne-offre");
    std::fs::create_dir_all(&vieux).expect("vieux");
    std::fs::write(vieux.join("CV.pdf"), b"%PDF-").expect("vieux CV");
    std::thread::sleep(Duration::from_millis(20));
    // Durée de vie de 10 ms : l'ancien export disparaît, le nouveau reste.
    let e = DossierExports::new(dossier.path().to_path_buf(), None).avec_duree_de_vie(Duration::from_millis(10));
    let s = serveur(Some(e)).await;
    let (erreur, texte) = appel(&s, "piece_jointe_cv", json!({"offre_id": OFFRE})).await;
    assert!(!erreur, "{texte}");
    assert!(!vieux.exists(), "ancien export supprimé");
    assert!(dossier.path().join("glassdoor-1010345803504/CV-Inès-Garnier.pdf").is_file());
    // Durée de vie par défaut (24 h) : un export récent n'est pas touché.
    let garde = DossierExports::new(dossier.path().to_path_buf(), None);
    assert_eq!(garde.nettoyer(), 0);
    assert!(dossier.path().join("glassdoor-1010345803504").is_dir());
}

#[tokio::test]
async fn sans_dossier_d_exports_refus_clair_et_base64_en_option() {
    let s = serveur(None).await;
    let (erreur, texte) = appel(&s, "piece_jointe_cv", json!({"offre_id": OFFRE})).await;
    assert!(erreur && texte.contains("TAMIS_EXPORTS"), "{texte}");
    let (erreur, texte) = appel(&s, "piece_jointe_cv", json!({"offre_id": OFFRE, "mode": "base64"})).await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert!(v["contenu_base64"].as_str().expect("base64").starts_with("JVBERi0"));
    assert!(v["attention"].as_str().expect("attention").contains("Déconseillé"));
}
