//! Ports : les traits que la couche adaptateurs implémente.
//! Une famille = un trait racine, documenté dans son propre fichier.

pub mod boite;
pub mod coffre;
pub mod connecteurs;
pub mod credits;
pub mod depot;
pub mod exports;
pub mod releve;
pub mod source;

pub use boite::{Boite, DepotEffectue, ErreurBoite, MessageBrouillon};
pub use coffre::{Coffre, LectureSecret};
pub use connecteurs::{Connecteurs, Verification};
pub use credits::BudgetCredits;
pub use depot::{
    Depot, DepotBrouillons, DepotCollectes, DepotOffres, DepotProfil, DepotReglages, ErreurDepot, Journal,
};
pub use exports::{ErreurExport, Exports, FichierExporte};
pub use releve::{OffreGratuite, ReleveBrightData, StatutLecture, UsageZone};
pub use source::{ErreurSource, LotCollecte, SourceOffres};
