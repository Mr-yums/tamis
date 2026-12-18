//! Contrôles AVANT tout appel : recherche valide, crédits sous le plafond du mois, accord de l'humain
//! pour l'agent, confirmation si la collecte peut dépasser les crédits gratuits (ou coûter de l'argent).

use tamis_domaine::ErreurDomaine;

use super::types::{ChoixSource, DemandeCollecte, Estimation};
use super::Collecte;
use crate::acteur::Acteur;
use crate::erreur::{ErreurService, Resultat};

impl Collecte {
    pub(super) async fn autoriser(
        &self,
        demande: &mut DemandeCollecte,
        acteur: &Acteur,
    ) -> Resultat<Estimation> {
        let plafonds = self.reglages.plafonds().await?;
        let sources = demande.sources_effectives();
        let reelle = sources.iter().any(|s| *s != ChoixSource::Demo);
        if let Some(r) = demande.recherche.take() {
            demande.recherche = Some(r.valider(plafonds.offres)?);
        } else if reelle {
            return Err(ErreurDomaine::RechercheInvalide(
                "une collecte Bright Data demande une recherche".into(),
            )
            .into());
        }
        let agent = matches!(acteur, Acteur::Agent(_));
        if agent && reelle && !plafonds.agent_sans_confirmation {
            return Err(ErreurService::Refus(
                "l'agent ne lance pas de collecte réelle sans ton accord : lance-la depuis l'interface, \
                 ou autorise l'agent dans Réglages › Collecte (toujours sous ton plafond de crédits)"
                    .into(),
            ));
        }
        let estimation = self.estimer(demande.recherche.as_ref(), &sources).await?;
        if let (Some(max), Some(restants)) = (estimation.credits_max, estimation.credits_restants) {
            if max > restants {
                return Err(ErreurService::Refus(format!(
                    "cette recherche peut consommer jusqu'à {max} crédits gratuits, il en reste {restants} \
                     sous ton plafond du mois : baisse le nombre d'offres ou relève le plafond dans Réglages"
                )));
            }
        }
        if let Some(raison) = &estimation.a_confirmer {
            if agent {
                return Err(ErreurService::Refus(format!(
                    "{raison} : seul l'humain peut l'accepter, depuis l'interface"
                )));
            }
            if !demande.confirmer_cout {
                return Err(ErreurService::ConfirmationRequise(raison.clone()));
            }
        }
        if estimation.payante {
            if agent && estimation.cout_estime_usd > plafonds.agent_usd {
                return Err(ErreurService::Refus(format!(
                    "coût estimé {:.2} $ au-delà du plafond de l'agent ({:.2} $) : demande à l'humain de lancer \
                     cette collecte depuis l'interface",
                    estimation.cout_estime_usd, plafonds.agent_usd
                )));
            }
            if !demande.confirmer_cout {
                return Err(ErreurService::ConfirmationRequise(estimation.phrase));
            }
        }
        Ok(estimation)
    }
}
