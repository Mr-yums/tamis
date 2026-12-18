//! Vérification d'une exigence proposée : citations retrouvées mot pour mot, obligatoire ou souhaitée,
//! nature (une année d'expérience ou un diplôme ne décide jamais du verdict).

use regex::Regex;

use crate::erreur::ErreurDomaine;
use crate::exigence::{Exigence, ExigenceProposee, Nature, Statut};
use crate::texte::{couper, est_cite, plier};

/// Mots d'une exigence d'ancienneté pure (« 3 ans d'expérience minimum », « profil confirmé ») : une fois
/// ces mots retirés, il ne reste aucun mot de métier.
const MOTS_ANCIENNETE: &[&str] = &[
    "un",
    "une",
    "deux",
    "trois",
    "quatre",
    "cinq",
    "six",
    "sept",
    "huit",
    "neuf",
    "dix",
    "an",
    "ans",
    "annee",
    "annees",
    "year",
    "years",
    "experience",
    "experiences",
    "experimente",
    "experimentee",
    "professionnelle",
    "professionnel",
    "significative",
    "solide",
    "minimum",
    "minimal",
    "au",
    "moins",
    "plus",
    "de",
    "d",
    "du",
    "des",
    "en",
    "dans",
    "le",
    "la",
    "les",
    "l",
    "et",
    "ou",
    "senior",
    "junior",
    "confirme",
    "confirmee",
    "anciennete",
    "niveau",
    "exigee",
    "exige",
    "requis",
    "requise",
    "obligatoire",
    "poste",
    "similaire",
    "equivalent",
    "equivalente",
    "vous",
    "avez",
    "justifiez",
    "d'au",
    "at",
    "least",
    "of",
    "with",
    "profil",
    "idealement",
    "souhaitee",
    "souhaite",
];

/// La citation présente-t-elle l'exigence comme un simple plus ?
pub(super) fn formulee_optionnelle(citation: &str) -> bool {
    let c = plier(citation);
    Regex::new(
        r"\b(?:souhaite|souhaitee|souhaitable|apprecie|appreciee|atout|un plus|idealement|serait un|nice to have|is a plus|bonus)\b",
    )
    .is_ok_and(|r| r.is_match(&c))
}

/// Le libellé ne parle que d'ancienneté (durée, niveau), sans mot de métier.
pub(super) fn anciennete_seule(libelle: &str) -> bool {
    let plie = plier(libelle);
    let mots: Vec<&str> = plie
        .split(|c: char| !c.is_alphabetic())
        .filter(|m| !m.is_empty())
        .collect();
    !mots.is_empty() && mots.iter().all(|m| MOTS_ANCIENNETE.contains(m))
}

/// Vérifie une exigence ; renvoie l'exigence corrigée et les alertes éventuelles.
pub(super) fn verifier_exigence(
    p: &ExigenceProposee,
    texte_offre: &str,
    texte_cv: &str,
) -> Result<(Exigence, Vec<String>), ErreurDomaine> {
    let mut statut = Statut::depuis_code(&p.statut)?;
    let mut nature = Nature::depuis_code(&p.nature)?;
    let libelle = couper(p.libelle.trim(), 160);
    if libelle.is_empty() {
        return Err(ErreurDomaine::ChampManquant("libellé d'exigence"));
    }
    let mut note = couper(p.note.trim(), 400);
    let mut alertes = Vec::new();
    let offre_citee = est_cite(&p.citation_offre, texte_offre);
    if !offre_citee {
        // Une citation introuvable n'est jamais affichée comme une citation : seulement dans la note.
        statut = Statut::AVerifier;
        note = format!(
            "Citation proposée introuvable dans l'offre, refusée : « {} ». À vérifier.",
            couper(p.citation_offre.trim(), 200)
        );
        alertes.push(format!("Citation de l'offre introuvable : {libelle}"));
    } else if statut.demande_preuve() && !est_cite(&p.citation_cv, texte_cv) {
        statut = Statut::AVerifier;
        note = "Preuve du CV introuvable dans le CV : à vérifier.".into();
        alertes.push(format!("Preuve du CV introuvable : {libelle}"));
    }
    let citation_cv = if est_cite(&p.citation_cv, texte_cv) {
        couper(p.citation_cv.trim(), 600)
    } else {
        String::new()
    };
    if nature == Nature::Competence && anciennete_seule(&libelle) {
        nature = Nature::Experience;
    }
    // Une exigence formulée comme optionnelle (« apprécié », « un plus »…) est souhaitée, jamais centrale.
    let optionnelle = offre_citee && formulee_optionnelle(&p.citation_offre);
    let obligatoire = p.obligatoire && !optionnelle;
    if p.obligatoire && optionnelle {
        alertes.push(format!(
            "Exigence formulée comme un plus dans l'offre, comptée souhaitée : {libelle}"
        ));
    }
    let central = p.central && obligatoire && nature.peut_etre_centrale();
    if p.central && !central {
        let raison = if !obligatoire {
            "exigence souhaitée"
        } else {
            "années, diplôme ou modalité"
        };
        alertes.push(format!("Non centrale ({raison}) : {libelle}"));
    }
    let exigence = Exigence {
        libelle,
        citation_offre: if offre_citee {
            couper(p.citation_offre.trim(), 600)
        } else {
            String::new()
        },
        terme: String::new(),
        citation_cv,
        statut,
        central,
        obligatoire,
        nature,
        alternatives: Vec::new(),
        note,
    };
    Ok((exigence, alertes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anciennete_pure_reconnue() {
        assert!(anciennete_seule("3 ans d'expérience minimum"));
        assert!(anciennete_seule("Profil confirmé"));
        assert!(!anciennete_seule("3 ans d'expérience en Python"));
        assert!(!anciennete_seule("Python"));
    }

    #[test]
    fn optionnelle_reconnue() {
        assert!(formulee_optionnelle("Une connaissance de Kafka serait un plus"));
        assert!(formulee_optionnelle("Docker apprécié"));
        assert!(!formulee_optionnelle("Python exigé"));
    }
}
