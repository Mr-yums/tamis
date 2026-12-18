//! Services de Tamis : les cas d'usage (collecter, trier, apprécier,
//! ranger, préparer les brouillons, compter) et les ports (traits) que les adaptateurs implémentent.
//! Cette couche ne connaît ni HTTP, ni SQLite, ni IMAP.

pub mod acteur;
pub mod application;
pub mod appreciations;
pub mod brouillons;
pub mod collecte;
pub mod compteurs;
pub mod consommation;
pub mod credits;
pub mod documents;
pub mod erreur;
pub mod fiche;
pub mod formulation;
pub mod horloge;
pub mod ports;
pub mod profils;
pub mod recherches;
pub mod redaction;
pub mod reglages;
pub mod secret;
pub mod sources;
pub mod tableau;
pub mod tri;
pub mod verrou;

pub use acteur::{Acteur, Evenement};
pub use application::Application;
pub use collecte::RapportCollecte;
pub use erreur::ErreurService;
pub use secret::Secret;
