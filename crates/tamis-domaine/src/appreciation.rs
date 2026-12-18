//! Appréciation d'une offre : le profil du candidat face au profil
//! recherché, exigence par exigence. Le verdict est CALCULÉ par la porte, jamais recopié de l'agent.

use serde::{Deserialize, Serialize};

use crate::exigence::Exigence;

/// Verdict calculé à partir des exigences centrales.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Toutes les exigences centrales sont couvertes, preuves à l'appui.
    Gardee,
    /// Au moins un doute sur une exigence centrale.
    AVerifier,
    /// Une exigence centrale manque nettement (citation de l'offre vérifiée).
    Ecartee,
}

/// Qui a produit l'appréciation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type", content = "nom")]
pub enum Auteur {
    /// Un agent IA branché par MCP (nom déclaré par l'agent).
    Agent(String),
    /// L'humain, depuis l'interface.
    Humain,
}

/// Appréciation vérifiée par la porte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appreciation {
    /// Besoin de l'entreprise, en une phrase.
    pub besoin: String,
    /// Ce que le candidat apporte à ce besoin, en une phrase.
    pub apport: String,
    /// Exigences, après vérification des citations.
    pub exigences: Vec<Exigence>,
    /// Verdict calculé.
    pub verdict: Verdict,
    /// Doute explicite exprimé par l'agent.
    pub doute: Option<String>,
    /// Alertes de la porte (citations introuvables, etc.).
    pub alertes: Vec<String>,
    /// Auteur.
    pub auteur: Auteur,
    /// Date et heure (RFC 3339).
    pub date: String,
}

impl Appreciation {
    /// Nombre d'exigences par statut : (✔, ✖, ?).
    #[must_use]
    pub fn bilan(&self) -> (usize, usize, usize) {
        use crate::exigence::Statut;
        let compte = |s: Statut| self.exigences.iter().filter(|e| e.statut == s).count();
        (
            compte(Statut::Ok),
            compte(Statut::Manque),
            compte(Statut::AVerifier),
        )
    }
}
