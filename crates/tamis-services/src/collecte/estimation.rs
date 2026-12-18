//! Estimation AVANT lancement : crédits consommés au plus, source par source (recherche web : les
//! recherches + une lecture par annonce ; jeux LinkedIn / Indeed / Glassdoor : 1 crédit par offre
//! livrée), restants sous le plafond du mois, et confirmation exigée si la collecte peut dépasser les
//! crédits gratuits du compte. La phrase affichée dit toujours ce qui sera consommé.

use tamis_domaine::texte::milliers;
use tamis_domaine::Recherche;

use super::types::{estimer_cout, montant, ChoixSource, Estimation, EstimationSource};
use super::Collecte;
use crate::credits::OFFRE_GRATUITE_PAR_MOIS;
use crate::erreur::{ErreurService, Resultat};
use crate::ports::BudgetCredits;

impl Collecte {
    /// Estime ce que coûtera une collecte avant lancement.
    pub async fn estimer(
        &self,
        recherche: Option<&Recherche>,
        choix: &[ChoixSource],
    ) -> Resultat<Estimation> {
        let nombre = recherche.map_or(0, |r| r.nombre);
        let mut detail = Vec::new();
        let mut cout = 0.0;
        let mut payante = false;
        for c in choix {
            let source = self.source(*c).await?;
            let credits_max = source.credits_max(nombre);
            if source.payante() {
                payante = true;
                cout += estimer_cout(u64::from(nombre), self.tarif_pour_mille_usd);
            }
            detail.push(EstimationSource {
                source: *c,
                nom: source.nom(),
                credits_max,
                detail: match (c, credits_max) {
                    (ChoixSource::Web, Some(m)) => format!(
                        "{} recherches + 1 lecture par annonce",
                        m.saturating_sub(u64::from(nombre))
                    ),
                    (_, Some(_)) => "1 crédit par offre livrée".into(),
                    (ChoixSource::Demo, None) => "offres déjà collectées, filtrées sur ta machine".into(),
                    _ => String::new(),
                },
            });
        }
        let total: Option<u64> = detail.iter().filter_map(|d| d.credits_max).reduce(|a, b| a + b);
        let mut estimation = Estimation {
            source: detail
                .iter()
                .map(|d| d.nom.clone())
                .collect::<Vec<_>>()
                .join(" + "),
            payante,
            nombre,
            cout_estime_usd: cout,
            phrase: "Démo : offres déjà collectées, filtrées sur ta machine · 0 $".into(),
            plafond_agent_usd: self.reglages.plafonds().await?.agent_usd,
            credits_max: None,
            credits_restants: None,
            detail,
            a_confirmer: None,
        };
        if payante {
            estimation.phrase = format!(
                "~{nombre} offres ≈ {} $ (estimation, {:.2} $ / 1 000 offres)",
                montant(cout),
                self.tarif_pour_mille_usd
            );
        } else if let Some(max) = total {
            self.estimer_credits(&mut estimation, max).await?;
        }
        Ok(estimation)
    }

    async fn estimer_credits(&self, estimation: &mut Estimation, max: u64) -> Resultat<()> {
        let (utilises, plafond) = self
            .reglages
            .credits()
            .await?
            .etat()
            .await
            .map_err(ErreurService::Stockage)?;
        let restants = plafond.saturating_sub(utilises);
        estimation.credits_max = Some(max);
        estimation.credits_restants = Some(restants);
        estimation.phrase = format!(
            "Jusqu'à {} crédits gratuits · 0 $ · {} restants ce mois sous ton plafond de {} (offre gratuite : \
             {} par mois, partagés avec tes autres usages)",
            milliers(max),
            milliers(restants),
            milliers(plafond),
            milliers(OFFRE_GRATUITE_PAR_MOIS)
        );
        // Bright Data ne bloque pas au-delà des crédits gratuits : la suite est facturée.
        estimation.a_confirmer = match self.consommation.restants_connus() {
            Some(reste) if max > reste => Some(format!(
                "Bright Data indique {} crédits gratuits restants ce mois : cette collecte peut en consommer \
                 {}, le reste serait facturé sur ton compte Bright Data",
                milliers(reste),
                milliers(max)
            )),
            None if utilises + max > OFFRE_GRATUITE_PAR_MOIS => Some(format!(
                "avec cette collecte, Tamis aurait consommé jusqu'à {} crédits ce mois, au-delà des {} gratuits : \
                 le reste serait facturé sur ton compte Bright Data",
                milliers(utilises + max),
                milliers(OFFRE_GRATUITE_PAR_MOIS)
            )),
            _ => None,
        };
        Ok(())
    }
}
