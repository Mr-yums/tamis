//! Le journal parle français : sujet séparé du verbe, verbe conjugué pour ce sujet, quantités
//! accordées, jamais de « (s) » ni de double espace, jamais un nom collé au verbe.

use std::path::PathBuf;

use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_domaine::{BrouillonPropose, Colonne, Fraicheur, Recherche};
use tamis_services::collecte::{ChoixSource, DemandeCollecte};
use tamis_services::reglages::{Plafonds, Secours};
use tamis_services::{Acteur, Evenement};

fn exemples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples")
}

/// Vérifie une ligne du journal ; renvoie la liste des fautes trouvées.
fn fautes(e: &Evenement) -> Vec<String> {
    let texte = e.texte();
    let mut f = Vec::new();
    let attendu = match &e.acteur {
        Acteur::Humain => "Tu".to_string(),
        Acteur::Agent(nom) => format!("L'agent {nom}"),
        Acteur::Systeme => "Tamis".to_string(),
    };
    if e.sujet != attendu {
        f.push(format!("sujet « {} » au lieu de « {attendu} »", e.sujet));
    }
    let verbe_ok = match e.acteur {
        Acteur::Humain => e.action.starts_with("as ") || e.action.starts_with("n'as "),
        _ => e.action.starts_with("a ") || e.action.starts_with("n'a "),
    };
    if !verbe_ok {
        f.push("verbe mal conjugué pour le sujet".into());
    }
    for interdit in ["(s)", "(e)", "(es)", "  ", " ,", " ."] {
        if texte.contains(interdit) {
            f.push(format!("« {interdit} » interdit"));
        }
    }
    for mot in ["snapshot", "rejou", "Toia", "Toi a", "Claudea"] {
        if texte.contains(mot) {
            f.push(format!("« {mot} » interdit"));
        }
    }
    if !texte.ends_with('.') {
        f.push("pas de point final".into());
    }
    f.into_iter().map(|x| format!("{texte} → {x}")).collect()
}

#[tokio::test]
async fn le_journal_est_en_francais_correct() {
    let c = ConnecteursReels::demonstration(exemples().join("snapshot-glassdoor-lyon-20.json"));
    let (app, _) = application_en_memoire(c, Secours::default(), 1.5).expect("application");
    let toi = Acteur::Humain;
    let agent = Acteur::Agent("Claude".into());
    let cv = std::fs::read_to_string(exemples().join("cv-ines-garnier.md")).expect("CV");
    app.profils.importer_cv(&cv, &toi).await.expect("CV");

    let recherche = Recherche {
        mots_cles: "data".into(),
        lieu: "Lyon".into(),
        pays: "FR".into(),
        nombre: 25,
        fraicheur: Fraicheur::Toutes,
        contrats: vec![],
        mode: tamis_domaine::Mode::Emploi,
    };
    for _ in 0..2 {
        let demande = DemandeCollecte {
            recherche: Some(recherche.clone()),
            source: ChoixSource::Demo,
            ..DemandeCollecte::default()
        };
        app.collecte.collecter(demande, &agent).await.expect("collecte");
    }
    let offres = app.tableau.lister(None).await.expect("offres");
    let offre = offres.first().map(|o| o.id.clone()).expect("une offre");
    let offre = offre.as_str();
    app.tableau
        .deplacer(offre, Colonne::Gardees, &toi)
        .await
        .expect("déplacée");
    let propose = BrouillonPropose {
        objet: "Candidature".into(),
        lettre: "Bonjour, je connais Kubernetes et Rust.".into(),
        cv_adapte: cv.clone(),
        ..BrouillonPropose::default()
    };
    // L'agent qui invente (Kubernetes, Rust) est refusé par la porte ; le candidat, lui, est averti.
    assert!(app.brouillons.enregistrer(offre, propose.clone(), &agent).await.is_err());
    app.brouillons
        .enregistrer(offre, propose, &toi)
        .await
        .expect("brouillon");
    app.brouillons.deposer(offre, &toi, false).await.expect("dépôt");
    app.brouillons.supprimer(offre, &toi).await.expect("suppression");
    app.reglages
        .enregistrer_gmail(Some("prenom.nom@example.com"), None, &toi)
        .await
        .expect("Gmail");
    app.reglages
        .changer_plafonds(
            Plafonds {
                offres: 1,
                agent_usd: 0.0,
                credits_mois: 1,
                agent_sans_confirmation: false,
            },
            &toi,
        )
        .await
        .expect("plafonds");

    let journal = app.journal(100).await.expect("journal");
    assert!(journal.len() >= 9, "journal trop court : {}", journal.len());
    let toutes: Vec<String> = journal.iter().flat_map(fautes).collect();
    assert!(toutes.is_empty(), "fautes :\n{}", toutes.join("\n"));

    let textes: Vec<String> = journal.iter().map(Evenement::texte).collect();
    let cherche = |debut: &str| textes.iter().any(|t| t.starts_with(debut));
    assert!(cherche(
        "Tu as enregistré ton compte Gmail (mot de passe chiffré)."
    ));
    assert!(cherche("Tamis a collecté 20 offres « data · Lyon » (démo) : "));
    assert!(cherche(
        "Tamis a de nouveau collecté 20 offres « data · Lyon » (démo, même recherche qu'à "
    ));
    assert!(cherche("L'agent Claude a proposé un brouillon pour « "));
    assert!(cherche("Tu as préparé un brouillon pour « "));
    assert!(textes
        .iter()
        .any(|t| t.contains(" alertes.") && t.contains(", avec ")));
    assert!(textes.iter().any(|t| t.contains("refusé par la porte (") && t.contains(" problèmes)")));
    assert!(cherche("Tu as réglé tes plafonds de collecte : 1 offre au plus"));
}
