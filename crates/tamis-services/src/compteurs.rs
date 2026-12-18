//! Compteur affiché en haut de l'interface.

use std::sync::Arc;

use tamis_domaine::{Colonne, Compteur};

use crate::collecte::ChoixSource;
use crate::erreur::Resultat;
use crate::horloge::aujourd_hui;
use crate::ports::Depot;

/// Service du compteur.
#[derive(Clone)]
pub struct Compteurs {
    depot: Arc<dyn Depot>,
    tarif_pour_mille_usd: f64,
}

impl Compteurs {
    /// Crée le service.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>, tarif_pour_mille_usd: f64) -> Self {
        Self {
            depot,
            tarif_pour_mille_usd,
        }
    }

    /// Calcule le compteur.
    pub async fn compteur(&self) -> Resultat<Compteur> {
        let offres = self.depot.offres().await?;
        let collectes = self.depot.collectes().await?;
        let jour = aujourd_hui();
        let genre = |r: &crate::RapportCollecte| {
            r.genre.unwrap_or(if r.payante {
                ChoixSource::Brightdata
            } else {
                ChoixSource::Demo
            })
        };
        let mut c = Compteur {
            offres_trouvees: offres.len() as u64,
            nouvelles_du_jour: offres.iter().filter(|o| o.premiere_vue == jour).count() as u64,
            cout_estime_usd: collectes
                .iter()
                .filter(|r| r.payante)
                .fold(0.0, |total, r| total + r.cout_estime_usd),
            // Seul le rejeu de la démo a un « coût d'origine » ; la recherche web gratuite n'en a pas.
            cout_origine_rejeu_usd: collectes
                .iter()
                .find(|r| r.reussie && genre(r) == ChoixSource::Demo)
                .map(|r| r.cout_estime_usd),
            collecte_reelle: collectes
                .iter()
                .any(|r| r.reussie && r.trouvees > 0 && genre(r) != ChoixSource::Demo),
            credits_du_mois: collectes
                .iter()
                .filter(|r| r.date.get(..7) == jour.get(..7))
                .map(|r| r.credits)
                .sum(),
            tarif_pour_mille_usd: self.tarif_pour_mille_usd,
            appreciees: offres.iter().filter(|o| o.appreciation.is_some()).count() as u64,
            ..Compteur::default()
        };
        if let Some(derniere) = collectes.first() {
            c.derniere_collecte = Some(derniere.date.clone());
            c.derniere_source = Some(derniere.source.clone());
            c.sans_texte_derniere = derniere.sans_texte;
        }
        for col in Colonne::TOUTES {
            let n = offres.iter().filter(|o| o.colonne == col).count() as u64;
            c.par_colonne.insert(col.code().to_string(), n);
        }
        Ok(c)
    }
}
