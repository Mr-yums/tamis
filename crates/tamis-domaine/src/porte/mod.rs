//! La porte : vérifie une appréciation proposée par un agent IA avant
//! de l'accepter. Chaque citation de l'offre doit exister dans l'offre, chaque preuve « ✔ » doit
//! exister dans le CV ; sinon l'exigence passe « à vérifier ». Le verdict est recalculé ici, de façon
//! déterministe : dans le doute, la porte bloque.

mod alternatives;
mod exigence;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::appreciation::{Appreciation, Auteur, Verdict};
use crate::erreur::ErreurDomaine;
use crate::exigence::{Exigence, ExigenceProposee, Statut};
use crate::texte::{couper, est_cite};

/// Nombre maximal d'exigences par appréciation.
pub const MAX_EXIGENCES: usize = 20;

/// Appréciation proposée par un agent (entrée de l'outil MCP `enregistrer_appreciation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppreciationProposee {
    /// Besoin de l'entreprise, en une phrase.
    pub besoin: String,
    /// Apport du candidat face à ce besoin, en une phrase.
    pub apport: String,
    /// Exigences avec leurs citations.
    pub exigences: Vec<ExigenceProposee>,
    /// Doute bloquant éventuel.
    #[serde(default)]
    pub doute: Option<String>,
}

/// Calcule le verdict : ✖ central vérifié → écartée ; tout central ✔ → gardée ; sinon (½ ou ? sur une
/// centrale) à vérifier.
#[must_use]
pub fn verdict(exigences: &[Exigence], doute: bool) -> Verdict {
    let centrales: Vec<&Exigence> = exigences.iter().filter(|e| e.central).collect();
    if centrales.iter().any(|e| e.statut == Statut::Manque) {
        return Verdict::Ecartee;
    }
    if doute || centrales.is_empty() || centrales.iter().any(|e| e.statut != Statut::Ok) {
        return Verdict::AVerifier;
    }
    Verdict::Gardee
}

/// Passe une appréciation proposée à travers la porte.
pub fn verifier(
    proposee: &AppreciationProposee,
    texte_offre: &str,
    texte_cv: &str,
    auteur: Auteur,
    date: String,
) -> Result<Appreciation, ErreurDomaine> {
    if proposee.exigences.is_empty() {
        return Err(ErreurDomaine::AppreciationVide);
    }
    if proposee.exigences.len() > MAX_EXIGENCES {
        return Err(ErreurDomaine::TropDExigences(MAX_EXIGENCES));
    }
    let besoin = couper(proposee.besoin.trim(), 400);
    let apport = couper(proposee.apport.trim(), 400);
    if besoin.is_empty() || apport.is_empty() {
        return Err(ErreurDomaine::ChampManquant("besoin et apport"));
    }
    let mut exigences = Vec::with_capacity(proposee.exigences.len());
    let mut alertes = Vec::new();
    for p in &proposee.exigences {
        let (mut e, a) = exigence::verifier_exigence(p, texte_offre, texte_cv)?;
        let (options, a_options) = alternatives::filtrer(&p.alternatives, &e.citation_offre, &e.libelle);
        e.alternatives = options;
        exigences.push(e);
        alertes.extend(a);
        alertes.extend(a_options);
    }
    alternatives::rattacher(&mut exigences, &mut alertes);
    if !exigences.iter().any(|e| e.central) {
        alertes.push("Aucune exigence centrale désignée : verdict « à vérifier ».".into());
    }
    let doute = proposee
        .doute
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(|d| couper(d, 400));
    let verdict = verdict(&exigences, doute.is_some());
    Ok(Appreciation {
        besoin,
        apport,
        exigences,
        verdict,
        doute,
        alertes,
        auteur,
        date,
    })
}

/// Revérifie une appréciation après changement de CV : une preuve qui n'existe plus dans le nouveau CV
/// fait repasser l'exigence « à vérifier », et le verdict est recalculé.
#[must_use]
pub fn reverifier(mut appreciation: Appreciation, texte_cv: &str) -> Appreciation {
    for e in &mut appreciation.exigences {
        if e.statut.demande_preuve() && !est_cite(&e.citation_cv, texte_cv) {
            e.statut = Statut::AVerifier;
            e.note = "Le CV a changé : preuve introuvable, à vérifier.".into();
        }
    }
    appreciation.verdict = verdict(&appreciation.exigences, appreciation.doute.is_some());
    appreciation
}
