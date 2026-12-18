//! Qui agit (humain ou agent) et journal des actions, affiché dans
//! l'interface pour que le candidat voie ce que l'agent a fait.

use serde::{Deserialize, Serialize};

use crate::formulation::Phrase;
use crate::horloge::horodatage;

/// Auteur d'une action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type", content = "nom")]
pub enum Acteur {
    /// Le candidat, depuis l'interface.
    Humain,
    /// Un agent IA, via MCP.
    Agent(String),
    /// Tamis lui-même (collecte, pré-filtre).
    Systeme,
}

impl Acteur {
    /// Libellé lisible.
    #[must_use]
    pub fn libelle(&self) -> String {
        match self {
            Acteur::Humain => "toi".to_string(),
            Acteur::Agent(nom) => match nom_agent(nom) {
                n if n.is_empty() => "l'agent IA".to_string(),
                n => format!("l'agent {n}"),
            },
            Acteur::Systeme => "Tamis".to_string(),
        }
    }
}

/// Une ligne du journal d'activité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evenement {
    /// Date et heure (RFC 3339).
    pub date: String,
    /// Auteur.
    pub acteur: Acteur,
    /// Sujet de la phrase (« Tu », « L'agent Claude », « Tamis »). Vide pour les anciennes lignes.
    #[serde(default)]
    pub sujet: String,
    /// Reste de la phrase, verbe conjugué en tête (« as enregistré ton compte Gmail. »).
    pub action: String,
    /// Offre concernée, s'il y en a une.
    pub offre_id: Option<String>,
}

impl Evenement {
    /// Ligne datée de maintenant, à partir d'une phrase formulée.
    #[must_use]
    pub fn new(acteur: &Acteur, phrase: Phrase, offre_id: Option<&str>) -> Self {
        Self {
            date: horodatage(),
            acteur: acteur.clone(),
            sujet: phrase.sujet,
            action: phrase.reste,
            offre_id: offre_id.map(str::to_string),
        }
    }

    /// Phrase complète (« Tu as enregistré ton compte Gmail. »).
    #[must_use]
    pub fn texte(&self) -> String {
        if self.sujet.is_empty() {
            self.action.clone()
        } else {
            format!("{} {}", self.sujet, self.action)
        }
    }
}

/// Nom lisible d'un client MCP (« claude-code » → « Claude Code ») ; vide pour un nom générique
/// (« agent », « client ») : la phrase dit alors « l'agent IA », jamais « l'agent agent ».
#[must_use]
pub fn nom_agent(brut: &str) -> String {
    let nom = brut.trim();
    let plie = nom.to_lowercase();
    if matches!(plie.as_str(), "" | "agent" | "client" | "mcp" | "unknown") {
        return String::new();
    }
    if plie == "claude-ai" {
        return "Claude".into();
    }
    nom.split(['-', '_'])
        .filter(|m| !m.is_empty())
        .map(|m| {
            let mut c = m.chars();
            c.next().map_or_else(String::new, |p| p.to_uppercase().collect::<String>() + c.as_str())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::nom_agent;

    #[test]
    fn noms_de_clients_lisibles() {
        assert_eq!(nom_agent("claude-code"), "Claude Code");
        assert_eq!(nom_agent("claude-ai"), "Claude");
        assert_eq!(nom_agent("agent"), "");
        assert_eq!(nom_agent("Claude"), "Claude");
    }
}
