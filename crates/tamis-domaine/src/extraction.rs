//! Extraction des exigences PAR RÈGLES (sans IA) : chaque terme du
//! vocabulaire trouvé dans l'offre devient une exigence, avec la phrase exacte de l'offre et, si le CV
//! mentionne le terme, la ligne exacte du CV. Les règles ne disent jamais ✖ : une absence dans le CV
//! reste « à vérifier ». Le jugement fin (central, manquant) appartient à l'agent IA.

use crate::exigence::{Exigence, Statut};
use crate::extrait;
use crate::profil::Profil;
use crate::segments::{decouper, nettoyer};
use crate::texte::plier;
use crate::vocabulaire::VOCABULAIRE;

/// Nombre maximal d'exigences extraites par offre (lisibilité de la carte).
pub const MAX_EXIGENCES: usize = 12;
const TITRES_PROFIL: &[&str] = &[
    "profil",
    "votre profil",
    "competences",
    "qualifications",
    "vous avez",
    "vous etes",
    "requirements",
    "ce que nous recherchons",
    "prerequis",
];
const NOTE_ACCROCHE: &str = "Seule mention : une phrase d'accroche, pas une exigence écrite";

/// Index de la première ligne qui ouvre la section « profil recherché », s'il y en a une.
fn debut_profil(texte: &str) -> Option<usize> {
    texte
        .lines()
        .position(|l| {
            let p = plier(nettoyer(l));
            p.len() < 60 && TITRES_PROFIL.iter().any(|t| p.starts_with(t))
        })
        .filter(|&i| i > 0)
}

/// Statut et note d'une exigence par règles. Sans CV : pas de verdict du tout (ni ✔ ni « à vérifier »).
fn statut(preuve: Option<&String>, profil: Option<&Profil>, accroche: bool) -> (Statut, String) {
    let base = match (preuve, profil) {
        (_, None) => (Statut::SansCv, String::new()),
        (Some(_), Some(_)) => (Statut::Ok, "Terme retrouvé dans le CV (règle, sans IA)".to_string()),
        (None, Some(_)) => (Statut::AVerifier, "Absent du CV : à vérifier".to_string()),
    };
    match (base, accroche) {
        ((s, n), true) if n.is_empty() => (s, NOTE_ACCROCHE.to_string()),
        ((s, n), true) => (s, format!("{n} · {NOTE_ACCROCHE}")),
        (b, false) => b,
    }
}

/// Extrait les exigences d'une offre et les confronte au CV.
#[must_use]
pub fn extraire(texte_offre: &str, profil: Option<&Profil>) -> Vec<Exigence> {
    let segments = decouper(texte_offre);
    let ligne_profil = debut_profil(texte_offre);
    let plie = plier(texte_offre);
    let mut exigences: Vec<(bool, Exigence)> = VOCABULAIRE
        .iter()
        .filter(|t| t.present_dans(&plie))
        .filter_map(|terme| {
            let ex = extrait::extraire(&segments, terme, ligne_profil)?;
            let dans_profil = ligne_profil.is_some_and(|l| {
                segments
                    .iter()
                    .any(|s| s.ligne >= l && terme.present_dans(&plier(s.texte)))
            });
            let preuve = profil.and_then(|p| p.ligne_qui_mentionne(terme));
            let (statut, note) = statut(preuve.as_ref(), profil, ex.accroche);
            Some((
                dans_profil,
                Exigence {
                    libelle: terme.libelle.to_string(),
                    citation_offre: ex.texte,
                    terme: ex.terme,
                    citation_cv: preuve.unwrap_or_default(),
                    statut,
                    central: false,
                    obligatoire: true,
                    nature: crate::exigence::Nature::Competence,
                    alternatives: Vec::new(),
                    note,
                },
            ))
        })
        .collect();
    // Section « profil » d'abord, ordre du vocabulaire ensuite (tri stable).
    exigences.sort_by_key(|(dans_profil, _)| !dans_profil);
    exigences
        .into_iter()
        .map(|(_, e)| e)
        .take(MAX_EXIGENCES)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texte::est_cite;

    const OFFRE: &str = "Notre société\nNous faisons du logiciel.\nProfil recherché\n• Vous maîtrisez Python et SQL.\n• Anglais lu.\n• Docker apprécié.";

    #[test]
    fn extrait_avec_citations_exactes() {
        let profil = Profil::depuis_cv("Camille\n- Python, pandas, SQL au quotidien").expect("CV valide");
        let ex = extraire(OFFRE, Some(&profil));
        let libelles: Vec<_> = ex.iter().map(|e| e.libelle.as_str()).collect();
        assert!(libelles.contains(&"Python"));
        assert!(libelles.contains(&"Docker / conteneurs"));
        for e in &ex {
            assert!(
                est_cite(&e.citation_offre, OFFRE),
                "citation offre : {}",
                e.citation_offre
            );
            if e.statut == Statut::Ok {
                assert!(est_cite(&e.citation_cv, &profil.texte));
            }
        }
        let docker = ex
            .iter()
            .find(|e| e.libelle.starts_with("Docker"))
            .expect("docker extrait");
        assert_eq!(docker.statut, Statut::AVerifier);
    }

    #[test]
    fn jamais_de_manque_par_regle() {
        let profil = Profil::depuis_cv("Camille\nCuisine").expect("CV valide");
        assert!(extraire(OFFRE, Some(&profil))
            .iter()
            .all(|e| e.statut != Statut::Manque));
    }
}

#[cfg(test)]
mod sans_cv {
    use super::*;

    #[test]
    fn sans_cv_aucun_verdict_ni_note() {
        let ex = extraire("Profil\nVous maîtrisez Python et SQL.", None);
        assert!(!ex.is_empty());
        assert!(ex.iter().all(|e| e.statut == Statut::SansCv && e.note.is_empty()));
    }
}
