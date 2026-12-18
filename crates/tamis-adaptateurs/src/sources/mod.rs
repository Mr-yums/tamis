//! Sources d'offres : recherche web avec l'offre gratuite de Bright Data (par défaut), jeux de données
//! Bright Data (LinkedIn Jobs, Indeed, Glassdoor : 1 crédit par offre livrée), rejeu d'un snapshot
//! JSON déjà collecté (démo, tests), et relevé de consommation du compte.

pub mod compte;
pub mod consommation;
pub mod diagnostic;
pub mod jeux;
pub mod listes;
pub mod recherche_web;
pub mod redirection;
pub mod refus;
pub mod rejeu;
pub mod scraper;
pub mod serp;

pub use recherche_web::RechercheWeb;
pub use rejeu::RejeuFichier;
pub use scraper::ScraperBrightData;
