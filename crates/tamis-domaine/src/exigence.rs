//! Une exigence de l'offre confrontée au CV, avec ses deux citations.

use serde::{Deserialize, Serialize};

use crate::erreur::ErreurDomaine;

/// Statut d'une exigence : ✔ remplie, ½ partielle, ✖ manquante, ? à vérifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Statut {
    /// ✔ Le CV couvre l'exigence (citation du CV à l'appui).
    Ok,
    /// ½ Le CV la couvre en partie (moins d'années que demandé, outil voisin…), citation du CV à l'appui.
    Partiel,
    /// ✖ Le CV ne couvre pas l'exigence.
    Manque,
    /// ? Doute : information absente ou citation non retrouvée.
    AVerifier,
    /// Aucun CV importé : l'exigence est listée sans verdict (règles seulement, jamais proposé par un agent).
    SansCv,
}

impl Statut {
    /// Lit un statut (« ok », « partiel », « manque », « a_verifier », et symboles ✔ ½ ✖ ?).
    pub fn depuis_code(code: &str) -> Result<Self, ErreurDomaine> {
        match code.trim() {
            "ok" | "✔" => Ok(Statut::Ok),
            "partiel" | "½" => Ok(Statut::Partiel),
            "manque" | "✖" => Ok(Statut::Manque),
            "a_verifier" | "?" => Ok(Statut::AVerifier),
            _ => Err(ErreurDomaine::StatutInconnu),
        }
    }

    /// Le CV apporte une preuve (remplie ou partielle) : une citation du CV est exigée.
    #[must_use]
    pub fn demande_preuve(self) -> bool {
        matches!(self, Statut::Ok | Statut::Partiel)
    }
}

/// Nature d'une exigence : elle dit si l'exigence peut décider du verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Nature {
    /// Compétence, technologie, livrable (défaut).
    #[default]
    Competence,
    /// Années d'expérience, séniorité, expérience d'un secteur.
    Experience,
    /// Diplôme, formation, certification.
    Diplome,
    /// Langue parlée ou écrite.
    Langue,
    /// Contrat, lieu, télétravail, date de début, salaire.
    Modalite,
}

impl Nature {
    /// Lit une nature (vide = compétence).
    pub fn depuis_code(code: &str) -> Result<Self, ErreurDomaine> {
        match code.trim() {
            "" | "competence" => Ok(Nature::Competence),
            "experience" => Ok(Nature::Experience),
            "diplome" => Ok(Nature::Diplome),
            "langue" => Ok(Nature::Langue),
            "modalite" => Ok(Nature::Modalite),
            _ => Err(ErreurDomaine::NatureInconnue),
        }
    }

    /// Une exigence de cette nature peut-elle être centrale ? Années, diplômes et modalités : jamais
    /// (points à confirmer en entretien, pas le cœur du métier).
    #[must_use]
    pub fn peut_etre_centrale(self) -> bool {
        matches!(self, Nature::Competence | Nature::Langue)
    }
}

fn vrai() -> bool {
    true
}

fn est_vrai(b: &bool) -> bool {
    *b
}

fn est_competence(n: &Nature) -> bool {
    *n == Nature::Competence
}

/// Exigence vérifiée, telle qu'affichée et stockée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exigence {
    /// Libellé court (ex. « Python », « 3 ans d'expérience en data »).
    pub libelle: String,
    /// Passage de l'offre, copié mot pour mot (« … » quand il est coupé).
    pub citation_offre: String,
    /// Mot(s) exact(s) de l'offre qui portent l'exigence, à mettre en évidence (vide si inconnu).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub terme: String,
    /// Passage du CV, copié mot pour mot (vide si absent).
    pub citation_cv: String,
    /// Statut après passage de la porte.
    pub statut: Statut,
    /// Exigence centrale du poste (décide du verdict).
    pub central: bool,
    /// Obligatoire (défaut) ou seulement souhaitée (« apprécié », « un plus ») : pèse moins dans le % de match.
    #[serde(default = "vrai", skip_serializing_if = "est_vrai")]
    pub obligatoire: bool,
    /// Nature de l'exigence.
    #[serde(default, skip_serializing_if = "est_competence")]
    pub nature: Nature,
    /// Options que l'offre accepte au choix (« AWS, GCP ou Azure ») : une seule suffit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<String>,
    /// Explication courte (raison du statut, ou alerte de la porte).
    pub note: String,
}

/// Exigence proposée par un agent, avant vérification par la porte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExigenceProposee {
    /// Libellé court.
    pub libelle: String,
    /// Citation de l'offre (doit exister dans le texte de l'offre).
    pub citation_offre: String,
    /// Citation du CV (doit exister dans le CV si le statut est « ok »).
    #[serde(default)]
    pub citation_cv: String,
    /// « ok », « partiel », « manque » ou « a_verifier ».
    pub statut: String,
    /// Exigence centrale du poste.
    #[serde(default)]
    pub central: bool,
    /// Obligatoire (défaut) ou souhaitée.
    #[serde(default = "vrai")]
    pub obligatoire: bool,
    /// « competence » (défaut), « experience », « diplome », « langue » ou « modalite ».
    #[serde(default)]
    pub nature: String,
    /// Options acceptées au choix par l'offre (chacune doit figurer dans la citation de l'offre).
    #[serde(default)]
    pub alternatives: Vec<String>,
    /// Justification courte.
    #[serde(default)]
    pub note: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuts_lus() {
        assert_eq!(Statut::depuis_code("ok"), Ok(Statut::Ok));
        assert_eq!(Statut::depuis_code("✖"), Ok(Statut::Manque));
        assert_eq!(Statut::depuis_code("a_verifier"), Ok(Statut::AVerifier));
        assert_eq!(Statut::depuis_code("partiel"), Ok(Statut::Partiel));
        assert!(Statut::Partiel.demande_preuve());
        assert!(Statut::depuis_code("peut-être").is_err());
    }
}
