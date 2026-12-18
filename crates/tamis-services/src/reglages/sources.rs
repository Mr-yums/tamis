//! Sources de collecte cochées (recherche web, LinkedIn Jobs, Indeed, Glassdoor) et identifiants des
//! jeux Bright Data. Une seule clé et une seule zone pour tout : rien n'est créé automatiquement chez
//! Bright Data.

use std::sync::Arc;

use serde_json::{json, Value};

use super::Reglages;
use crate::acteur::Acteur;
use crate::collecte::ChoixSource;
use crate::erreur::{ErreurService, Resultat};
use crate::ports::{BudgetCredits, SourceOffres};
use crate::sources::{JeuBrightData, ReglagesSources};

const SOURCES: &str = "collecte.sources";

impl Reglages {
    /// Sources cochées et identifiants (défaut : recherche web seule, identifiants du catalogue).
    pub async fn sources(&self) -> Resultat<ReglagesSources> {
        Ok(match self.depot.valeur(SOURCES).await? {
            None => ReglagesSources::default(),
            Some(v) => serde_json::from_value::<ReglagesSources>(v)
                .ok()
                .and_then(|r| r.valider().ok())
                .unwrap_or_else(|| {
                    tracing::warn!("sources de collecte illisibles : recherche web seule par défaut");
                    ReglagesSources::default()
                }),
        })
    }

    /// Enregistre les sources cochées et les identifiants.
    pub async fn changer_sources(&self, sources: ReglagesSources, acteur: &Acteur) -> Resultat<Value> {
        let sources = sources.valider().map_err(ErreurService::Refus)?;
        self.depot.ecrire_valeur(SOURCES, &json!(sources)).await?;
        let noms: Vec<&str> = sources.actives.iter().map(|s| s.court()).collect();
        let action = if noms.is_empty() {
            "décoché toutes les sources de collecte (démo seulement)".to_string()
        } else {
            format!("choisi {{tes}} sources de collecte : {}", noms.join(", "))
        };
        self.noter(acteur, &action).await?;
        self.etat().await
    }

    /// État des sources pour l'écran (cochée, utilisable, identifiant, documentation).
    pub async fn etat_sources(&self) -> Resultat<Value> {
        let r = self.sources().await?;
        let cle = self.cle_brightdata().await?.is_some();
        let zone = !self.zone().await?.is_empty();
        let mut liste = vec![json!({
            "code": ChoixSource::Web,
            "nom": "Recherche web",
            "cochee": r.actives.contains(&ChoixSource::Web),
            "utilisable": cle && zone,
            "manque": if !cle { "clé Bright Data" } else if !zone { "zone Web Unlocker" } else { "" },
            "cout": "1 crédit par recherche, par page de liste et par annonce lue",
        })];
        for jeu in JeuBrightData::TOUS {
            liste.push(json!({
                "code": jeu.choix(),
                "nom": jeu.libelle(),
                "cochee": r.actives.contains(&jeu.choix()),
                "utilisable": cle,
                "manque": if cle { "" } else { "clé Bright Data" },
                "cout": "1 crédit par offre livrée",
                "id_jeu": r.id(jeu),
                "id_par_defaut": jeu.id_par_defaut(),
                "documentation": jeu.documentation(),
            }));
        }
        Ok(json!(liste))
    }

    /// Source d'un jeu de données si une clé est configurée.
    pub async fn source_jeu(&self, jeu: JeuBrightData) -> Resultat<Option<Arc<dyn SourceOffres>>> {
        let id = self.sources().await?.id(jeu).to_string();
        let budget: Arc<dyn BudgetCredits> = Arc::new(self.credits().await?.pour(jeu.choix()));
        Ok(self
            .cle_brightdata()
            .await?
            .map(|c| self.connecteurs.jeu(c, jeu, &id, budget)))
    }
}
