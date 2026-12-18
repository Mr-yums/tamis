//! Réglages de la recherche web gratuite : zone Bright Data (Web Unlocker) utilisée pour la recherche
//! et la lecture des annonces, compteur de crédits du mois. La zone n'est pas un secret.

use std::sync::Arc;

use serde_json::{json, Value};

use super::{Reglages, CLE_BRIGHTDATA};
use crate::acteur::Acteur;
use crate::collecte::ChoixSource;
use crate::credits::{etat_json, CreditsMensuels};
use crate::erreur::{ErreurService, Resultat};
use crate::ports::{BudgetCredits, SourceOffres};

const ZONE: &str = "brightdata.zone";

/// Nom de zone plausible : lettres, chiffres, « _ » et « - » (format des zones Bright Data).
fn format_zone(zone: &str) -> Result<String, String> {
    let z = zone.trim();
    let ok = (1..=64).contains(&z.len())
        && z.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if ok {
        Ok(z.to_string())
    } else {
        Err("nom de zone invalide : lettres, chiffres, « _ » ou « - » (ex. tamis_unlocker)".into())
    }
}

impl Reglages {
    /// Zone Web Unlocker choisie (vide si aucune).
    pub async fn zone(&self) -> Resultat<String> {
        Ok(match self.depot.valeur(ZONE).await? {
            Some(Value::String(z)) => z,
            _ => String::new(),
        })
    }

    /// Enregistre la zone Web Unlocker.
    pub async fn changer_zone(&self, zone: &str, acteur: &Acteur) -> Resultat<Value> {
        let zone = format_zone(zone).map_err(ErreurService::Refus)?;
        self.depot.ecrire_valeur(ZONE, &json!(zone)).await?;
        self.noter(
            acteur,
            &format!("choisi la zone Bright Data « {zone} » pour la recherche web"),
        )
        .await?;
        self.etat().await
    }

    /// Compteur de crédits du mois, borné par le plafond réglé.
    pub async fn credits(&self) -> Resultat<CreditsMensuels> {
        let plafond = u64::from(self.plafonds().await?.credits_mois);
        Ok(CreditsMensuels::new(self.depot.clone(), plafond))
    }

    /// État des crédits pour l'écran (utilisés ce mois, plafond, offre publiée).
    pub async fn etat_credits(&self) -> Resultat<Value> {
        let credits = self.credits().await?;
        let (utilises, plafond) = credits.etat().await.map_err(ErreurService::Stockage)?;
        let par_source = credits.par_source().await.map_err(ErreurService::Stockage)?;
        Ok(etat_json(utilises, plafond, &par_source))
    }

    /// Source « recherche web » si une clé ET une zone sont configurées.
    pub async fn source_web(&self) -> Resultat<Option<Arc<dyn SourceOffres>>> {
        let (cle, _) = self
            .secret(CLE_BRIGHTDATA, self.secours.brightdata_cle.as_ref())
            .await?;
        let zone = self.zone().await?;
        let budget: Arc<dyn BudgetCredits> = Arc::new(self.credits().await?.pour(ChoixSource::Web));
        Ok(cle
            .filter(|_| !zone.is_empty())
            .map(|c| self.connecteurs.recherche_web(c, &zone, budget)))
    }
}

#[cfg(test)]
mod tests {
    use super::format_zone;

    #[test]
    fn zone_valide() {
        assert_eq!(format_zone(" tamis_unlocker ").as_deref(), Ok("tamis_unlocker"));
        assert!(format_zone("").is_err());
        assert!(format_zone("zone avec espace").is_err());
        assert!(format_zone("a/b").is_err());
    }
}
