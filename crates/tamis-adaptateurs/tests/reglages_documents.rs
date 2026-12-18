//! Réglages (secrets chiffrés), collecte paramétrable et bibliothèque de documents, de bout en bout
//! sur les vraies offres rejouées. Aucun appel payant, aucun vrai compte.

use std::path::PathBuf;
use std::sync::Arc;

use tamis_adaptateurs::boites::faux_imap::FauxImap;
use tamis_adaptateurs::coffre::CoffreChiffre;
use tamis_adaptateurs::connecteurs::{ConnecteursReels, ServeurImap};
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_adaptateurs::stockage::SqliteDepot;
use tamis_domaine::{BrouillonPropose, Colonne, Contrat, EtatDocument, Fraicheur, Recherche};
use tamis_services::collecte::{ChoixSource, DemandeCollecte};
use tamis_services::reglages::Secours;
use tamis_services::{Acteur, Application, ErreurService};

const CLE_BD: &str = "cle-brightdata-tres-secrete-7f3a";
const MDP: &str = "demo-demo-demo-demo";

fn exemples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples")
}

async fn faux_imap() -> u16 {
    let ecouteur = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("port");
    let port = ecouteur.local_addr().expect("adresse").port();
    tokio::spawn(FauxImap::new("demo@example.com", MDP).servir(ecouteur));
    port
}

fn connecteurs(port: u16) -> ConnecteursReels {
    let mut c = ConnecteursReels::demonstration(exemples().join("snapshot-glassdoor-lyon-20.json"));
    c.boite_imposee = None;
    c.api_brightdata = "http://127.0.0.1:9".into();
    c.imap = ServeurImap {
        hote: "127.0.0.1".into(),
        port,
        chiffrement: false,
    };
    c
}

fn sur_disque(dossier: &std::path::Path, port: u16) -> Application {
    let depot = SqliteDepot::ouvrir(&dossier.join("tamis.sqlite")).expect("base");
    let coffre = CoffreChiffre::ouvrir(depot.clone(), &dossier.join("cle-secrets")).expect("coffre");
    Application::new(
        Arc::new(depot),
        Arc::new(coffre),
        Arc::new(connecteurs(port)),
        Secours::default(),
        1.5,
    )
}

/// GARDE — ne pas supprimer : protège le chiffrement des secrets. Voir AGENTS.md.
#[tokio::test]
async fn garde_secrets_chiffres_masques_et_relus_apres_redemarrage() {
    let port = faux_imap().await;
    let dossier = tempfile::tempdir().expect("dossier");
    let app = sur_disque(dossier.path(), port);
    let etat = app
        .reglages
        .enregistrer_brightdata(CLE_BD, &Acteur::Humain)
        .await
        .expect("clé");
    assert_eq!(etat["brightdata"]["cle"]["masque"], "•••• 7f3a");
    assert_eq!(etat["brightdata"]["cle"]["provenance"], "reglages");
    let etat = app
        .reglages
        .enregistrer_gmail(Some("demo@example.com"), Some(MDP), &Acteur::Humain)
        .await
        .expect("gmail");
    assert_eq!(etat["configure"]["gmail"], true);
    let tout = format!("{etat}{:?}", app.journal(50).await.expect("journal"));
    assert!(
        !tout.contains(CLE_BD) && !tout.contains(MDP),
        "secret dans l'état ou le journal"
    );

    // Clé de chiffrement : créée en 600 dans le volume.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dossier.path().join("cle-secrets"))
            .expect("clé")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    // Aucun secret en clair dans les fichiers de la base (base + journal WAL).
    drop(app);
    for entree in std::fs::read_dir(dossier.path()).expect("dossier") {
        let chemin = entree.expect("entrée").path();
        let octets = std::fs::read(&chemin).expect("lecture");
        let texte = String::from_utf8_lossy(&octets);
        if !chemin.ends_with("cle-secrets") {
            assert!(
                !texte.contains(CLE_BD) && !texte.contains(MDP),
                "secret en clair dans {chemin:?}"
            );
        }
    }
    // Redémarrage : même clé de chiffrement, secrets relus ; test Gmail = LOGIN puis LOGOUT.
    let app = sur_disque(dossier.path(), port);
    let v = app.reglages.tester_gmail(None, None).await.expect("test");
    assert!(v.reussie, "{}", v.message);
    assert!(v.portee.contains("rien n'est déposé"));
    let v = app
        .reglages
        .tester_gmail(None, Some("mauvais-mot-de-passe"))
        .await
        .expect("test");
    assert!(!v.reussie && !v.message.contains("mauvais-mot-de-passe"));
    // Suppression : plus rien, provenance « absente ».
    let etat = app
        .reglages
        .supprimer_brightdata(&Acteur::Humain)
        .await
        .expect("suppression");
    assert_eq!(etat["brightdata"]["cle"]["present"], false);
    assert_eq!(etat["brightdata"]["cle"]["provenance"], "absente");
}

#[tokio::test]
async fn variable_d_environnement_en_secours_avec_sa_provenance() {
    let secours = Secours {
        brightdata_cle: Some(tamis_adaptateurs::Secret::new(CLE_BD)),
        ..Secours::default()
    };
    let (app, _) = application_en_memoire(connecteurs(1), secours, 1.5).expect("application");
    let etat = app.reglages.etat().await.expect("état");
    assert_eq!(etat["brightdata"]["cle"]["provenance"], "environnement");
    assert!(!etat.to_string().contains(CLE_BD));
}

fn recherche(mots: &str, lieu: &str, nombre: u32) -> Recherche {
    Recherche {
        mots_cles: mots.into(),
        lieu: lieu.into(),
        pays: "FR".into(),
        nombre,
        fraicheur: Fraicheur::Toutes,
        contrats: vec![],
        mode: tamis_domaine::Mode::Emploi,
    }
}

#[tokio::test]
async fn collecte_demo_filtree_et_confirmation_avant_appel_payant() {
    let secours = Secours {
        brightdata_cle: Some(tamis_adaptateurs::Secret::new(CLE_BD)),
        ..Secours::default()
    };
    let (app, _) = application_en_memoire(connecteurs(1), secours, 1.5).expect("application");
    let demande = |r: Recherche, source| DemandeCollecte {
        recherche: Some(r),
        source,
        ..DemandeCollecte::default()
    };
    let r = app
        .collecte
        .collecter(
            demande(recherche("data", "Lyon", 3), ChoixSource::Demo),
            &Acteur::Humain,
        )
        .await
        .expect("démo");
    assert!(r.trouvees <= 3 && r.trouvees > 0, "{r:?}");
    assert!(r.hors_recherche > 0);
    assert!(r.cout_estime_usd >= 0.0 && !r.payante);
    let mut cdd = recherche("ingénieur", "", 20);
    cdd.contrats = vec![Contrat::Freelance];
    let r = app
        .collecte
        .collecter(demande(cdd, ChoixSource::Demo), &Acteur::Humain)
        .await
        .expect("démo");
    assert!(r.ecartees_apres_coup > 0, "{r:?}");
    // Glassdoor se compte en crédits (1 par offre livrée) : réservés avant le déclenchement, rendus
    // quand rien n'a pu être lancé (l'API pointe vers un port fermé).
    let e = app
        .collecte
        .collecter(
            demande(recherche("data", "Lyon", 40), ChoixSource::Brightdata),
            &Acteur::Humain,
        )
        .await
        .expect_err("API injoignable");
    assert!(e.to_string().contains("déclenchement"), "{e}");
    let credits = app.reglages.etat_credits().await.expect("crédits");
    assert_eq!(credits["utilises_ce_mois"], 0, "{credits}");
    // Recherche enregistrée puis relancée.
    let s = app
        .recherches
        .enregistrer("Data Lyon", recherche("data", "Lyon", 10))
        .await
        .expect("enregistrée");
    assert_eq!(s.id, "data-lyon");
    let relance = DemandeCollecte {
        recherche: Some(s.recherche.clone()),
        recherche_id: Some(s.id.clone()),
        ..DemandeCollecte::default()
    };
    app.collecte
        .collecter(relance, &Acteur::Humain)
        .await
        .expect("relance");
    assert!(app
        .recherches
        .lire("data-lyon")
        .await
        .expect("lue")
        .lancee_le
        .is_some());
    let historique = app.collectes().await.expect("historique");
    assert_eq!(
        historique[0].criteres.as_ref().map(|c| c.mots_cles.as_str()),
        Some("data")
    );
}

#[tokio::test]
async fn bibliotheque_de_documents_cycle_complet() {
    let mut c = connecteurs(1);
    c.boite_imposee = ConnecteursReels::demonstration(PathBuf::new()).boite_imposee;
    let (app, _) = application_en_memoire(c, Secours::default(), 1.5).expect("application");
    let cv = std::fs::read_to_string(exemples().join("cv-ines-garnier.md")).expect("CV");
    app.profils.importer_cv(&cv, &Acteur::Humain).await.expect("CV");
    app.collecte
        .collecter(DemandeCollecte::default(), &Acteur::Systeme)
        .await
        .expect("collecte");
    let offre = "glassdoor-1010345803504";
    app.tableau
        .deplacer(offre, Colonne::Gardees, &Acteur::Humain)
        .await
        .expect("gardée");
    let propose = BrouillonPropose {
        objet: "Candidature".into(),
        lettre: "Bonjour, je fiabilise des pipelines Python et Kubernetes.".into(),
        cv_adapte: format!("{cv}\nAjout : pipelines Airflow en production."),
        ..BrouillonPropose::default()
    };
    app.brouillons
        .enregistrer(offre, propose, &Acteur::Humain)
        .await
        .expect("brouillon");
    let docs = app.documents.lister().await.expect("liste");
    assert_eq!(docs.len(), 3);
    let lettre = docs
        .iter()
        .find(|d| d.id == format!("lettre-{offre}"))
        .expect("lettre");
    assert!(lettre.alertes.iter().any(|a| a.contains("Kubernetes")));
    let lu = app.documents.lire(&format!("cv-{offre}")).await.expect("lu");
    assert!(lu["diff"]["ajouts"].as_u64().expect("ajouts") >= 1);
    // Édition, dépôt (boîte de démonstration), suppression humaine seulement.
    app.documents
        .modifier(
            &format!("lettre-{offre}"),
            "Bonjour, lettre relue.",
            &Acteur::Humain,
        )
        .await
        .expect("modifiée");
    app.brouillons
        .deposer(offre, &Acteur::Humain, false)
        .await
        .expect("déposé");
    // Second dépôt : jamais en silence (doublon dans Gmail). L'humain confirme, l'agent est refusé.
    let deuxieme = app.brouillons.deposer(offre, &Acteur::Humain, false).await;
    assert!(
        matches!(&deuxieme, Err(ErreurService::ConfirmationRequise(m)) if m.contains("déjà dans")),
        "{deuxieme:?}"
    );
    let agent = app
        .brouillons
        .deposer(offre, &Acteur::Agent("x".into()), true)
        .await;
    assert!(matches!(agent, Err(ErreurService::Refus(_))));
    app.brouillons
        .deposer(offre, &Acteur::Humain, true)
        .await
        .expect("redéposé après confirmation");
    let docs = app.documents.lister().await.expect("liste");
    assert!(docs.iter().any(|d| d.etat == EtatDocument::Depose));
    let refus = app
        .documents
        .supprimer(&format!("cv-{offre}"), &Acteur::Agent("x".into()))
        .await;
    assert!(refus.is_err());
    let s = app
        .documents
        .supprimer(&format!("cv-{offre}"), &Acteur::Humain)
        .await
        .expect("supprimé");
    assert!(s.etait_depose && s.message.contains("reste dans"));
    let o = app.tableau.offre(offre).await.expect("offre");
    assert_eq!(o.colonne, Colonne::Gardees);
    assert!(!o.a_brouillon);
    // Nouveau CV de base : version 2, la 1 est conservée.
    app.profils
        .importer_cv(&format!("{cv}\nNouvelle ligne"), &Acteur::Humain)
        .await
        .expect("v2");
    let docs = app.documents.lister().await.expect("liste");
    assert!(docs
        .iter()
        .any(|d| d.id == "cv-base-1" && d.etat == EtatDocument::Ancien));
    assert!(docs
        .iter()
        .any(|d| d.id == "cv-base-2" && d.etat == EtatDocument::Actuel));
}
