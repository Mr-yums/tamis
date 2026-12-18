//! Boîtes mail. Toutes implémentent le trait `Boite`, qui ne sait que
//! DÉPOSER un brouillon : aucun code d'envoi (SMTP ou autre) n'existe dans Tamis.

pub mod faux_imap;
pub mod imap;
pub mod memoire;
pub mod mime;

pub use imap::{BoiteImap, ConfigImap};
pub use memoire::BoiteMemoire;
