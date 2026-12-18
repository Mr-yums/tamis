//! Adaptateurs de Tamis : ils implémentent les ports de
//! `tamis-services` avec de vraies technologies (SQLite, coffre chiffré, HTTP Bright Data, IMAP Gmail).

pub mod boites;
pub mod coffre;
pub mod connecteurs;
pub mod essai;
pub mod exports;
pub mod secret;
pub mod sources;
pub mod stockage;

pub use secret::Secret;
