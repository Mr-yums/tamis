//! Alternatives d'une offre (« AWS, GCP ou Azure ») : une seule option suffit. Deux garde-fous :
//! 1. une option déclarée par l'agent doit figurer dans la citation de l'offre ;
//! 2. une exigence « manque » qui n'est qu'une autre option d'une exigence prouvée (même passage de
//!    l'offre, options reliées par « ou ») est rattachée à celle-ci au lieu d'être comptée comme manque.

use regex::Regex;

use crate::exigence::{Exigence, Statut};
use crate::texte::plier;

/// Mots trop généraux pour repérer une option dans une citation.
const MOTS_VIDES: &[&str] = &[
    "de",
    "des",
    "du",
    "en",
    "et",
    "ou",
    "la",
    "le",
    "les",
    "un",
    "une",
    "avec",
    "sur",
    "pour",
    "cloud",
    "experience",
    "maitrise",
    "connaissance",
    "connaissances",
    "pratique",
    "outil",
    "outils",
    "langage",
    "base",
    "bases",
    "donnees",
    "plateforme",
    "environnement",
    "competence",
    "competences",
    "ans",
];

/// Garde les options présentes dans la citation de l'offre ; les autres sont signalées.
pub(super) fn filtrer(options: &[String], citation_offre: &str, libelle: &str) -> (Vec<String>, Vec<String>) {
    let citation = plier(citation_offre);
    let mut gardees = Vec::new();
    let mut alertes = Vec::new();
    for o in options.iter().map(|o| o.trim()).filter(|o| !o.is_empty()).take(8) {
        if citation.contains(&plier(o)) {
            if !gardees.iter().any(|g: &String| plier(g) == plier(o)) {
                gardees.push(o.to_string());
            }
        } else {
            alertes.push(format!(
                "Option « {o} » absente de la citation de l'offre, ignorée : {libelle}"
            ));
        }
    }
    (gardees, alertes)
}

/// Position (début, fin) dans la citation pliée du premier mot significatif du libellé.
fn position(libelle: &str, citation: &str) -> Option<(usize, usize)> {
    let plie = plier(libelle);
    let candidats = std::iter::once(plie.as_str()).chain(
        plie.split(|c: char| !(c.is_alphanumeric() || "+#.".contains(c)))
            .filter(|m| m.len() >= 2 && !MOTS_VIDES.contains(m)),
    );
    for mot in candidats {
        let motif = format!(r"(?:^|[^\w]){}(?:$|[^\w])", regex::escape(mot));
        if let Some(m) = Regex::new(&motif).ok().and_then(|r| r.find(citation)) {
            let debut = m.start() + citation[m.start()..].find(mot).unwrap_or(0);
            return Some((debut, debut + mot.len()));
        }
    }
    None
}

/// Les deux options sont-elles reliées par « ou » dans la citation (« A ou B », « A, B ou C », « A/B ») ?
fn reliees_par_ou(citation: &str, a: (usize, usize), b: (usize, usize)) -> bool {
    let (premier, second) = if a.0 <= b.0 { (a, b) } else { (b, a) };
    if second.0 < premier.1 {
        return false;
    }
    let entre = &citation[premier.1..second.0];
    if entre.chars().count() > 60 {
        return false;
    }
    let ou = Regex::new(r"(?:^|[^\w])(?:ou|or)(?:$|[^\w])|/");
    if ou.as_ref().is_ok_and(|r| r.is_match(entre)) {
        return true;
    }
    // « A, B ou C » : entre A et B une simple virgule, le « ou » vient après B.
    let apres: String = citation[second.1..].chars().take(40).collect();
    entre.trim() == ","
        && Regex::new(r"^[\s,\w+#.'-]*?(?:^|[^\w])(?:ou|or)(?:$|[^\w])").is_ok_and(|r| r.is_match(&apres))
}

/// Les deux exigences citent-elles le même passage de l'offre ?
fn meme_passage(a: &str, b: &str) -> bool {
    let (a, b) = (plier(a), plier(b));
    !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a))
}

/// Rattache chaque « manque » qui n'est qu'une autre option d'une exigence prouvée.
pub(super) fn rattacher(exigences: &mut Vec<Exigence>, alertes: &mut Vec<String>) {
    let mut i = 0;
    while i < exigences.len() {
        let rattachee = if exigences[i].statut == Statut::Manque {
            (0..exigences.len()).find(|&j| j != i && couvre(&exigences[j], &exigences[i]))
        } else {
            None
        };
        match rattachee {
            Some(j) => {
                let option = exigences.remove(i);
                let j = if j > i { j - 1 } else { j };
                let cible = &mut exigences[j];
                if !cible
                    .alternatives
                    .iter()
                    .any(|a| plier(a) == plier(&option.libelle))
                {
                    cible.alternatives.push(option.libelle.clone());
                }
                alertes.push(format!(
                    "« {} » n'est pas un manque : l'offre accepte une option au choix et « {} » est prouvé.",
                    option.libelle, cible.libelle
                ));
            }
            None => i += 1,
        }
    }
}

/// `prouvee` (remplie ou partielle) couvre-t-elle `option`, autre choix du même passage ?
fn couvre(prouvee: &Exigence, option: &Exigence) -> bool {
    if !prouvee.statut.demande_preuve() || !meme_passage(&prouvee.citation_offre, &option.citation_offre) {
        return false;
    }
    let citation = plier(if prouvee.citation_offre.len() >= option.citation_offre.len() {
        &prouvee.citation_offre
    } else {
        &option.citation_offre
    });
    match (
        position(&prouvee.libelle, &citation),
        position(&option.libelle, &citation),
    ) {
        (Some(a), Some(b)) => reliees_par_ou(&citation, a, b),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ex(libelle: &str, statut: Statut, citation: &str) -> Exigence {
        Exigence {
            libelle: libelle.into(),
            citation_offre: citation.into(),
            terme: String::new(),
            citation_cv: String::new(),
            statut,
            central: false,
            obligatoire: true,
            nature: crate::exigence::Nature::Competence,
            alternatives: vec![],
            note: String::new(),
        }
    }

    #[test]
    fn options_reliees_par_ou_rattachees() {
        let c = "Expérience sur un cloud public (AWS, GCP ou Azure)";
        let mut v = vec![
            ex("AWS", Statut::Ok, c),
            ex("GCP", Statut::Manque, c),
            ex("Azure", Statut::Manque, c),
        ];
        let mut alertes = vec![];
        rattacher(&mut v, &mut alertes);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].alternatives, vec!["GCP".to_string(), "Azure".to_string()]);
        assert_eq!(alertes.len(), 2);
    }

    #[test]
    fn options_reliees_par_et_restent_des_manques() {
        let c = "Vous maîtrisez Python et Kubernetes";
        let mut v = vec![ex("Python", Statut::Ok, c), ex("Kubernetes", Statut::Manque, c)];
        rattacher(&mut v, &mut vec![]);
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn passages_differents_restent_des_manques() {
        let mut v = vec![
            ex("AWS", Statut::Ok, "Cloud AWS ou Azure"),
            ex("Java", Statut::Manque, "Java obligatoire"),
        ];
        rattacher(&mut v, &mut vec![]);
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn option_hors_citation_ignoree() {
        let (g, a) = filtrer(
            &["AWS".into(), "Azure".into(), "OVH".into()],
            "un cloud (AWS ou Azure)",
            "Cloud",
        );
        assert_eq!(g, vec!["AWS".to_string(), "Azure".to_string()]);
        assert_eq!(a.len(), 1);
    }
}
