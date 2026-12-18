//! Rédaction (passe C) : la porte des lettres et des messages (citations de l'offre, preuves du CV,
//! faits non appuyés), les messages types du mode Freelance et le modèle de base sans IA.

pub mod controle;
pub mod faits;
pub mod messages;
pub mod modele_base;

pub use controle::{controler, Controle, Sources};
pub use faits::{faits_non_appuyes, FaitNonAppuye};
pub use messages::{modeles_par_defaut, problemes_message, remplir, Contexte, ModeleMessage, Usage};
pub use modele_base::{lettre_de_base, AUTEUR_MODELE};
