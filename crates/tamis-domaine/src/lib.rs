//! Domaine de Tamis : les notions métier et leurs règles, sans aucune
//! entrée/sortie. Les autres couches (services, adaptateurs, interfaces) dépendent de celle-ci, jamais
//! l'inverse.

pub mod annonce;
pub mod appreciation;
pub mod attributs;
pub mod brouillon;
pub mod compteur;
pub mod criteres;
pub mod diff;
pub mod document;
pub mod erreur;
pub mod exigence;
pub mod extraction;
pub mod extrait;
pub mod fiche;
pub mod lien;
pub mod mode;
pub mod offre;
pub mod page;
pub mod pdf;
pub mod porte;
pub mod profil;
pub mod recherche;
pub mod redaction;
pub mod requete;
pub mod score;
pub mod segments;
pub mod texte;
pub mod vocabulaire;

pub use appreciation::{Appreciation, Auteur, Verdict};
pub use brouillon::{Appui, Brouillon, BrouillonPropose, Genre, VoieGmail};
pub use compteur::Compteur;
pub use criteres::{Criteres, Prefiltre};
pub use document::{Document, EtatDocument, RefDocument, TypeDocument, VersionCv};
pub use erreur::ErreurDomaine;
pub use exigence::{Exigence, ExigenceProposee, Nature, Statut};
pub use fiche::{Champ, FicheProfil, Origine, PropositionFiche};
pub use mode::Mode;
pub use offre::{Colonne, Offre, OffreBrute};
pub use porte::AppreciationProposee;
pub use profil::Profil;
pub use score::ScoreMatch;
pub use recherche::{Contrat, Fraicheur, Recherche, RechercheEnregistree};
