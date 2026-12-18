//! Rejeu d'un snapshot Bright Data enregistré dans un fichier : aucun
//! appel réseau, aucun coût. Sert à la démonstration et aux tests.

use std::path::PathBuf;

use async_trait::async_trait;
use tamis_domaine::Recherche;
use tamis_services::ports::{ErreurSource, LotCollecte, SourceOffres};

use super::jeux::{lot_depuis_snapshot, Glassdoor};

/// Source qui relit un snapshot JSON.
#[derive(Debug, Clone)]
pub struct RejeuFichier {
    chemin: PathBuf,
}

impl RejeuFichier {
    /// Crée la source.
    #[must_use]
    pub fn new(chemin: PathBuf) -> Self {
        Self { chemin }
    }
}

#[async_trait]
impl SourceOffres for RejeuFichier {
    fn nom(&self) -> String {
        "Démo · offres Glassdoor déjà collectées".into()
    }

    fn payante(&self) -> bool {
        false
    }

    fn filtre_a_la_source(&self) -> bool {
        false
    }

    async fn collecter(&self, _recherche: Option<&Recherche>) -> Result<LotCollecte, ErreurSource> {
        let contenu = tokio::fs::read_to_string(&self.chemin)
            .await
            .map_err(|e| ErreurSource(format!("fichier de démonstration illisible : {e}")))?;
        lot_depuis_snapshot(&contenu, &Glassdoor).map_err(ErreurSource)
    }
}
