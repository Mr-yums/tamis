//! Serveur MCP (Model Context Protocol) de Tamis. Un agent IA (Claude
//! Code ou autre) s'y branche en stdio ou en HTTP local et travaille avec les mêmes règles que
//! l'interface : la porte vérifie ses citations, il ne peut ni envoyer ni marquer « envoyée ».

pub mod outils;
pub mod protocole;
pub mod stdio;

pub use protocole::ServeurMcp;

/// Règles que l'agent doit suivre, servies par l'outil `lire_regles` et à l'initialisation.
pub const REGLES: &str = include_str!("../../../docs/regles-agent.md");
