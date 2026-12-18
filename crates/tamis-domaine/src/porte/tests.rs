//! Tests de la porte : citations, verdict, statuts partiels, exigences souhaitées, alternatives.

use super::*;
use crate::exigence::Nature;

const OFFRE: &str = "Profil recherché : vous maîtrisez Python et SQL. Une expérience Kubernetes est exigée.";
const CV: &str = "Camille\n5 ans de Python et de SQL en production.";

fn exigence(statut: &str, citation_offre: &str, citation_cv: &str, central: bool) -> ExigenceProposee {
    ExigenceProposee {
        libelle: "x".into(),
        citation_offre: citation_offre.into(),
        citation_cv: citation_cv.into(),
        statut: statut.into(),
        central,
        obligatoire: true,
        nature: String::new(),
        alternatives: vec![],
        note: String::new(),
    }
}

fn passer(exigences: Vec<ExigenceProposee>) -> Appreciation {
    let p = AppreciationProposee {
        besoin: "b".into(),
        apport: "a".into(),
        exigences,
        doute: None,
    };
    verifier(&p, OFFRE, CV, Auteur::Agent("test".into()), "2026-12-13".into()).expect("valide")
}

#[test]
fn citations_vraies_gardee() {
    let a = passer(vec![exigence(
        "ok",
        "vous maîtrisez Python et SQL",
        "5 ans de Python",
        true,
    )]);
    assert_eq!(a.verdict, Verdict::Gardee);
    assert!(a.alertes.is_empty());
}

/// GARDE — ne pas supprimer : protège la porte des citations. Voir AGENTS.md.
#[test]
fn garde_citation_offre_inventee_passe_a_verifier() {
    let a = passer(vec![exigence("manque", "Java obligatoire", "", true)]);
    assert_eq!(a.exigences[0].statut, Statut::AVerifier);
    assert_eq!(a.verdict, Verdict::AVerifier, "un ✖ inventé ne doit pas écarter");
    assert!(
        a.exigences[0].citation_offre.is_empty(),
        "jamais affichée comme citation"
    );
    assert!(a.exigences[0].note.contains("Java obligatoire"));
}

/// GARDE — ne pas supprimer : protège la porte des citations. Voir AGENTS.md.
#[test]
fn garde_preuve_cv_inventee_passe_a_verifier() {
    let a = passer(vec![exigence(
        "ok",
        "vous maîtrisez Python et SQL",
        "expert Python 10 ans",
        true,
    )]);
    assert_eq!(a.exigences[0].statut, Statut::AVerifier);
    assert_eq!(a.verdict, Verdict::AVerifier);
}

#[test]
fn manque_central_verifie_ecarte() {
    let a = passer(vec![
        exigence("ok", "vous maîtrisez Python et SQL", "5 ans de Python", true),
        exigence("manque", "Une expérience Kubernetes est exigée", "", true),
    ]);
    assert_eq!(a.verdict, Verdict::Ecartee);
}

#[test]
fn sans_central_a_verifier() {
    let a = passer(vec![exigence(
        "ok",
        "vous maîtrisez Python et SQL",
        "5 ans de Python",
        false,
    )]);
    assert_eq!(a.verdict, Verdict::AVerifier);
    assert_eq!(a.alertes.len(), 1);
}

#[test]
fn changement_de_cv_reverifie() {
    let a = passer(vec![exigence(
        "ok",
        "vous maîtrisez Python et SQL",
        "5 ans de Python",
        true,
    )]);
    let a = reverifier(a, "Camille\nCuisine lyonnaise");
    assert_eq!(a.verdict, Verdict::AVerifier);
}

#[test]
fn vide_refusee() {
    let p = AppreciationProposee {
        besoin: "b".into(),
        apport: "a".into(),
        exigences: vec![],
        doute: None,
    };
    assert!(verifier(&p, OFFRE, CV, Auteur::Humain, String::new()).is_err());
}

#[test]
fn exigence_optionnelle_jamais_centrale() {
    const O: &str = "Python exigé. Une expérience Kubernetes serait un plus.";
    let p = AppreciationProposee {
        besoin: "b".into(),
        apport: "a".into(),
        exigences: vec![
            exigence("ok", "Python exigé", "5 ans de Python", true),
            exigence("manque", "Une expérience Kubernetes serait un plus", "", true),
        ],
        doute: None,
    };
    let a = verifier(&p, O, CV, Auteur::Humain, "2026-12-13".into()).expect("valide");
    assert!(!a.exigences[1].central);
    assert_eq!(a.verdict, Verdict::Gardee);
}

fn proposee(exigences: Vec<ExigenceProposee>) -> AppreciationProposee {
    AppreciationProposee {
        besoin: "b".into(),
        apport: "a".into(),
        exigences,
        doute: None,
    }
}

#[test]
fn partiel_exige_une_preuve_du_cv() {
    let a = passer(vec![exigence(
        "partiel",
        "vous maîtrisez Python et SQL",
        "",
        true,
    )]);
    assert_eq!(a.exigences[0].statut, Statut::AVerifier);
    let a = passer(vec![exigence(
        "partiel",
        "vous maîtrisez Python et SQL",
        "5 ans de Python",
        true,
    )]);
    assert_eq!(a.exigences[0].statut, Statut::Partiel);
    assert_eq!(
        a.verdict,
        Verdict::AVerifier,
        "une centrale partielle ne garde pas l'offre"
    );
}

#[test]
fn annees_d_experience_jamais_centrales() {
    const O: &str = "Vous justifiez de 5 ans d'expérience minimum. Python exigé.";
    let mut annees = exigence("manque", "5 ans d'expérience minimum", "", true);
    annees.libelle = "5 ans d'expérience minimum".into();
    let p = proposee(vec![
        annees,
        exigence("ok", "Python exigé", "5 ans de Python", true),
    ]);
    let a = verifier(&p, O, CV, Auteur::Humain, String::new()).expect("valide");
    assert_eq!(a.exigences[0].nature, Nature::Experience);
    assert!(!a.exigences[0].central);
    assert_eq!(a.verdict, Verdict::Gardee, "des années manquantes n'écartent pas");
}

#[test]
fn alternatives_aws_gcp_azure_une_seule_suffit() {
    const O: &str = "Une expérience sur un cloud public (AWS, GCP ou Azure) est attendue.";
    const C: &str = "Déploiement de services sur AWS (Lambda, S3).";
    let c = "cloud public (AWS, GCP ou Azure)";
    let mut aws = exigence("ok", c, "Déploiement de services sur AWS", true);
    aws.libelle = "AWS".into();
    let mut gcp = exigence("manque", c, "", true);
    gcp.libelle = "GCP".into();
    let mut azure = exigence("manque", c, "", true);
    azure.libelle = "Azure".into();
    let a = verifier(
        &proposee(vec![aws, gcp, azure]),
        O,
        C,
        Auteur::Humain,
        String::new(),
    )
    .expect("valide");
    assert_eq!(a.exigences.len(), 1);
    assert_eq!(
        a.exigences[0].alternatives,
        vec!["GCP".to_string(), "Azure".to_string()]
    );
    assert_eq!(a.verdict, Verdict::Gardee, "Azure et GCP ne sont pas des manques");
}

#[test]
fn alternatives_declarees_par_l_agent() {
    const O: &str = "Une expérience sur un cloud public (AWS, GCP ou Azure) est attendue.";
    let mut cloud = exigence("ok", "cloud public (AWS, GCP ou Azure)", "5 ans de Python", true);
    cloud.alternatives = vec!["AWS".into(), "GCP".into(), "Azure".into(), "OVH".into()];
    let a = verifier(&proposee(vec![cloud]), O, CV, Auteur::Humain, String::new()).expect("valide");
    assert_eq!(a.exigences[0].alternatives.len(), 3);
    assert!(a.alertes.iter().any(|x| x.contains("OVH")));
}

#[test]
fn souhaitee_declaree_reste_souhaitee() {
    let mut e = exigence("manque", "Une expérience Kubernetes est exigée", "", false);
    e.obligatoire = false;
    let a = passer(vec![
        exigence("ok", "vous maîtrisez Python et SQL", "5 ans de Python", true),
        e,
    ]);
    assert!(!a.exigences[1].obligatoire);
}

#[test]
fn nature_inconnue_refusee() {
    let mut e = exigence("ok", "vous maîtrisez Python et SQL", "5 ans de Python", true);
    e.nature = "astrologie".into();
    assert!(verifier(&proposee(vec![e]), OFFRE, CV, Auteur::Humain, String::new()).is_err());
}
