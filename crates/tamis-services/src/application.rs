//! Façade : assemble les services autour d'un stockage, d'un coffre chiffré et
//! des connecteurs (sources, boîtes). L'interface HTTP et le serveur MCP passent tous deux par elle (mêmes règles partout).

use std::sync::Arc;

use crate::acteur::Evenement;
use crate::appreciations::Appreciations;
use crate::brouillons::{Brouillons, ExportCv};
use crate::collecte::Collecte;
use crate::compteurs::Compteurs;
use crate::consommation::Consommation;
use crate::documents::Documents;
use crate::erreur::Resultat;
use crate::ports::{Coffre, Connecteurs, Depot, Exports};
use crate::profils::Profils;
use crate::recherches::Recherches;
use crate::redaction::Redaction;
use crate::reglages::{Reglages, Secours};
use crate::tableau::Tableau;
use crate::tri::Tri;

/// L'application Tamis, prête à servir.
#[derive(Clone)]
pub struct Application {
    depot: Arc<dyn Depot>,
    /// Collecte des offres.
    pub collecte: Collecte,
    /// Tri automatique sans IA.
    pub tri: Tri,
    /// Appréciations d'agent (porte).
    pub appreciations: Appreciations,
    /// Tableau.
    pub tableau: Tableau,
    /// Brouillons.
    pub brouillons: Brouillons,
    /// CV exporté en fichier (pièce jointe par référence).
    pub export_cv: ExportCv,
    /// Rédaction sans IA et messages types.
    pub redaction: Redaction,
    /// Compteur.
    pub compteurs: Compteurs,
    /// Profil et critères.
    pub profils: Profils,
    /// Réglages (clés chiffrées, plafonds).
    pub reglages: Reglages,
    /// Recherches enregistrées.
    pub recherches: Recherches,
    /// Bibliothèque de documents.
    pub documents: Documents,
    /// Consommation Bright Data (compteur local + relevé réel).
    pub consommation: Consommation,
}

impl Application {
    /// Assemble l'application.
    #[must_use]
    pub fn new(
        depot: Arc<dyn Depot>,
        coffre: Arc<dyn Coffre>,
        connecteurs: Arc<dyn Connecteurs>,
        secours: Secours,
        tarif_pour_mille_usd: f64,
    ) -> Self {
        let tri = Tri::new(depot.clone());
        let reglages = Reglages::new(depot.clone(), coffre, connecteurs, secours);
        let brouillons = Brouillons::new(depot.clone(), reglages.clone());
        let profils = Profils::new(depot.clone(), tri.clone());
        let tableau = Tableau::new(depot.clone());
        let consommation = Consommation::new(reglages.clone());
        Self {
            collecte: Collecte::new(
                depot.clone(),
                reglages.clone(),
                consommation.clone(),
                tarif_pour_mille_usd,
            ),
            consommation,
            appreciations: Appreciations::new(depot.clone()),
            documents: Documents::new(brouillons.clone(), profils.clone(), tableau.clone()),
            redaction: Redaction::new(depot.clone(), brouillons.clone()),
            tableau,
            export_cv: ExportCv::new(brouillons.clone(), None),
            brouillons,
            compteurs: Compteurs::new(depot.clone(), tarif_pour_mille_usd),
            profils,
            recherches: Recherches::new(depot.clone()),
            reglages,
            tri,
            depot,
        }
    }

    /// Branche le dossier des exports (CV joint par référence de fichier).
    #[must_use]
    pub fn avec_exports(mut self, exports: Arc<dyn Exports>) -> Self {
        self.export_cv = ExportCv::new(self.brouillons.clone(), Some(exports));
        self
    }

    /// Dernières lignes du journal d'activité.
    pub async fn journal(&self, limite: usize) -> Resultat<Vec<Evenement>> {
        // Sujet reformulé à la lecture : les anciennes lignes disaient « L'agent claude-code ».
        let mut lignes = self.depot.journal(limite).await?;
        for e in lignes.iter_mut().filter(|e| matches!(e.acteur, crate::Acteur::Agent(_))) {
            e.sujet = crate::formulation::sujet(&e.acteur);
        }
        Ok(lignes)
    }

    /// Historique des collectes.
    pub async fn collectes(&self) -> Resultat<Vec<crate::RapportCollecte>> {
        Ok(self.depot.collectes().await?)
    }
}
