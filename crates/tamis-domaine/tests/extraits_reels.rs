//! Extraits d'offre sur un vrai texte LinkedIn (retours à la ligne perdus
//! à la collecte) et cas limites : extrait court, centré sur le terme, borné aux mots, jamais le même
//! long bloc pour plusieurs exigences, phrase d'exigence préférée à l'accroche.

use tamis_domaine::extraction::extraire;
use tamis_domaine::extrait::EXTRAIT_MAX;
use tamis_domaine::texte::est_cite;
use tamis_domaine::{Exigence, Profil, Statut};

const LINKEDIN: &str = include_str!("offres/linkedin-developpeur-python-lyon.txt");

fn exigence<'a>(ex: &'a [Exigence], libelle: &str) -> &'a Exigence {
    ex.iter()
        .find(|e| e.libelle == libelle)
        .unwrap_or_else(|| unreachable!("exigence « {libelle} » absente"))
}

/// Chaque bout entre « … » commence et finit sur un mot entier de la source.
fn borne_aux_mots(citation: &str, source: &str) -> bool {
    citation
        .split('…')
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .all(|f| {
            let Some(i) = source.find(f) else { return false };
            let avant = source[..i].chars().last();
            let apres = source[i + f.len()..].chars().next();
            avant.is_none_or(|c| !c.is_alphanumeric()) && apres.is_none_or(|c| !c.is_alphanumeric())
        })
}

#[test]
fn offre_linkedin_extraits_courts_et_cites() {
    let ex = extraire(LINKEDIN, None);
    assert!(ex.len() >= 8);
    for e in &ex {
        assert!(est_cite(&e.citation_offre, LINKEDIN), "non cité : {}", e.citation_offre);
        assert!(borne_aux_mots(&e.citation_offre, LINKEDIN), "mot coupé : {}", e.citation_offre);
        assert!(e.citation_offre.chars().count() <= EXTRAIT_MAX + 4, "trop long : {}", e.citation_offre);
        assert!(!e.terme.is_empty() && e.citation_offre.contains(&e.terme), "terme : {e:?}");
    }
}

#[test]
fn offre_linkedin_les_quatre_exigences_signalees() {
    let ex = extraire(LINKEDIN, None);
    let python = exigence(&ex, "Python");
    assert_eq!(python.citation_offre, "Langage : Python 3.10+, typage et tests (pytest)");
    assert_eq!(python.terme, "Python");
    let sql = exigence(&ex, "SQL");
    assert_eq!(sql.citation_offre, "Données : PostgreSQL, SQLAlchemy, Redis, messaging (RabbitMQ ou Kafka)");
    assert_eq!(sql.terme, "PostgreSQL");
    let docker = exigence(&ex, "Docker / conteneurs");
    let kube = exigence(&ex, "Kubernetes");
    assert_eq!(docker.citation_offre, "CI/CD et qualité : GitLab CI ou GitHub Actions, Docker, Kubernetes, SonarQube");
    assert_eq!(kube.terme, "Kubernetes");
    assert_eq!(docker.terme, "Docker");
    let pandas = exigence(&ex, "Pandas / NumPy");
    assert!(pandas.citation_offre.starts_with("Bonus : sensibilité data ou IA (pandas"), "{}", pandas.citation_offre);
}

#[test]
fn jamais_le_meme_bloc_pour_des_puces_differentes() {
    let ex = extraire(LINKEDIN, None);
    let sql = &exigence(&ex, "SQL").citation_offre;
    let cloud = &exigence(&ex, "Cloud AWS").citation_offre;
    let docker = &exigence(&ex, "Docker / conteneurs").citation_offre;
    assert_ne!(sql, cloud);
    assert_ne!(sql, docker);
    assert_ne!(cloud, docker);
}

#[test]
fn sans_cv_pas_de_verdict_avec_cv_comparaison() {
    assert!(extraire(LINKEDIN, None).iter().all(|e| e.statut == Statut::SansCv && e.note.is_empty()));
    let profil = Profil::depuis_cv("Camille\n- Python et Docker en production").unwrap_or_else(|_| unreachable!());
    let ex = extraire(LINKEDIN, Some(&profil));
    assert_eq!(exigence(&ex, "Python").statut, Statut::Ok);
    assert_eq!(exigence(&ex, "Kubernetes").statut, Statut::AVerifier);
}

#[test]
fn accroche_seule_signalee() {
    let offre = "Chez nous, Python est partout et on aime le code propre. Rejoins une équipe soudée.";
    let ex = extraire(offre, None);
    let python = exigence(&ex, "Python");
    assert!(python.note.contains("accroche"), "{python:?}");
}

#[test]
fn accroche_ecartee_quand_une_exigence_existe() {
    let offre = "Python est partout chez nous. Stack : Python 3.12, Django.";
    let python = exigence(&extraire(offre, None), "Python").clone();
    assert_eq!(python.citation_offre, "Stack : Python 3.12, Django.");
    assert!(python.note.is_empty());
}

#[test]
fn longue_phrase_sans_ponctuation_coupee_aux_mots() {
    let mots = "nous cherchons quelqu'un de motivé pour rejoindre une équipe qui travaille sur des sujets variés";
    let offre = format!("{mots} {mots} avec Kubernetes en production {mots} {mots}");
    let kube = exigence(&extraire(&offre, None), "Kubernetes").clone();
    assert!(kube.citation_offre.starts_with("… ") && kube.citation_offre.ends_with(" …"), "{}", kube.citation_offre);
    assert!(borne_aux_mots(&kube.citation_offre, &offre));
    assert!(est_cite(&kube.citation_offre, &offre));
    let (avant, apres) = kube.citation_offre.split_once("Kubernetes").unwrap_or_default();
    let ecart = avant.chars().count().abs_diff(apres.chars().count());
    assert!(ecart < 40, "terme pas centré : {}", kube.citation_offre);
}

#[test]
fn texte_avec_retours_a_la_ligne_inchange() {
    let offre = "Profil recherché\n• Vous maîtrisez Python et SQL.\n• Docker apprécié.";
    let ex = extraire(offre, None);
    assert_eq!(exigence(&ex, "Python").citation_offre, "Vous maîtrisez Python et SQL.");
    assert_eq!(exigence(&ex, "Docker / conteneurs").citation_offre, "Docker apprécié.");
}
