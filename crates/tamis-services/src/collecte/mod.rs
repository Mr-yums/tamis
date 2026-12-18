//! Collecte : l'utilisateur choisit QUOI collecter (recherche) et OÙ (démo, recherche web, LinkedIn
//! Jobs, Indeed, Glassdoor — plusieurs sources possibles, lancées l'une après l'autre). Ce que la
//! collecte consommera est montré avant ; tout reste sous le plafond mensuel de crédits ; l'agent ne
//! lance rien de réel sans l'accord de l'humain (option dans Réglages). Les offres sans texte sont
//! refusées visiblement.

use std::sync::Arc;

use tamis_domaine::{ErreurDomaine, OffreBrute, Recherche};

use crate::consommation::Consommation;

use crate::acteur::{Acteur, Evenement};
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::{bilan_collecte, phrase_collecte};
use crate::horloge::{aujourd_hui, horodatage};
use crate::ports::{Depot, SourceOffres};
use crate::reglages::Reglages;
use crate::tri::nouvelle_offre;
use crate::verrou::Verrou;

mod autorisation;
mod estimation;
mod types;

use types::fait;
pub use types::{estimer_cout, ChoixSource, DemandeCollecte, Estimation, EstimationSource, RapportCollecte};

/// Service de collecte.
#[derive(Clone)]
pub struct Collecte {
    depot: Arc<dyn Depot>,
    reglages: Reglages,
    consommation: Consommation,
    tarif_pour_mille_usd: f64,
    en_cours: Verrou,
}

impl Collecte {
    /// Crée le service.
    #[must_use]
    pub fn new(
        depot: Arc<dyn Depot>,
        reglages: Reglages,
        consommation: Consommation,
        tarif_pour_mille_usd: f64,
    ) -> Self {
        Self {
            depot,
            reglages,
            consommation,
            tarif_pour_mille_usd,
            en_cours: Verrou::default(),
        }
    }

    /// Vrai si une collecte est en cours.
    #[must_use]
    pub fn en_cours(&self) -> bool {
        self.en_cours.occupe()
    }

    /// Tarif utilisé pour l'estimation.
    #[must_use]
    pub fn tarif(&self) -> f64 {
        self.tarif_pour_mille_usd
    }

    async fn source(&self, choix: ChoixSource) -> Resultat<Arc<dyn SourceOffres>> {
        let sans_cle = || ErreurService::Refus("aucune clé Bright Data : ajoute-la dans Réglages".into());
        match (choix, choix.jeu()) {
            (ChoixSource::Demo, _) => Ok(self.reglages.source_demo()),
            (ChoixSource::Web, _) => self.reglages.source_web().await?.ok_or_else(|| {
                ErreurService::Refus(
                    "recherche web : ajoute ta clé Bright Data et le nom de ta zone Web Unlocker dans Réglages"
                        .into(),
                )
            }),
            (_, Some(jeu)) => self.reglages.source_jeu(jeu).await?.ok_or_else(sans_cle),
            (_, None) => Err(sans_cle()),
        }
    }

    async fn clore(&self, rapport: RapportCollecte) -> Resultat<RapportCollecte> {
        let precedentes = self.depot.collectes().await?;
        let deja_a = precedentes
            .iter()
            .find(|c| c.resume == rapport.resume && c.payante == rapport.payante)
            .filter(|c| c.date.get(..10) == rapport.date.get(..10))
            .and_then(|c| c.date.get(11..16));
        let phrase = phrase_collecte(&fait(&rapport, deja_a));
        self.depot.enregistrer_collecte(&rapport).await?;
        self.depot
            .noter(&Evenement::new(&Acteur::Systeme, phrase, None))
            .await?;
        // Le relevé réel gardé en mémoire ne reflète plus cette collecte.
        if rapport.credits > 0 {
            self.consommation.invalider();
        }
        if rapport.reussie {
            Ok(rapport)
        } else {
            Err(ErreurService::Source(rapport.erreurs.join(" ; ")))
        }
    }

    /// Lance une collecte sur une ou plusieurs sources (l'une après l'autre).
    pub async fn collecter(
        &self,
        mut demande: DemandeCollecte,
        acteur: &Acteur,
    ) -> Resultat<RapportCollecte> {
        let _jeton = self.en_cours.prendre().ok_or_else(|| {
            ErreurService::Refus(
                "une collecte est déjà en cours : attends sa fin avant d'en lancer une autre".into(),
            )
        })?;
        self.autoriser(&mut demande, acteur).await?;
        let choix = demande.sources_effectives();
        let mut sources = Vec::new();
        for c in &choix {
            sources.push((*c, self.source(*c).await?));
        }
        let recherche = demande.recherche.clone();
        let plusieurs = sources.len() > 1;
        let mut rapport = RapportCollecte {
            date: horodatage(),
            source: if plusieurs {
                choix.iter().map(|c| c.court()).collect::<Vec<_>>().join(" + ")
            } else {
                sources.first().map(|(_, s)| s.nom()).unwrap_or_default()
            },
            payante: sources.iter().any(|(_, s)| s.payante()),
            resume: recherche
                .as_ref()
                .map_or_else(|| "toutes les offres de la démo".into(), Recherche::resume),
            criteres: recherche.clone(),
            lancee_par: acteur.libelle(),
            genre: choix.first().copied(),
            sources: if plusieurs { choix.clone() } else { Vec::new() },
            ..RapportCollecte::default()
        };
        let mut offres = Vec::new();
        let mut filtre_a_la_source = true;
        let mut interrompue = false;
        for (code, source) in &sources {
            let lot = match source.collecter(recherche.as_ref()).await {
                Ok(lot) => lot,
                Err(e) => {
                    let prefixe = if plusieurs {
                        format!("{} : ", code.court())
                    } else {
                        String::new()
                    };
                    rapport.erreurs.push(format!("{prefixe}{}", e.0));
                    continue;
                }
            };
            filtre_a_la_source &= source.filtre_a_la_source();
            if let Some(raison) = &lot.interruption {
                interrompue = true;
                let prefixe = if plusieurs { format!("{} : ", code.court()) } else { String::new() };
                rapport.erreurs.push(format!("{prefixe}{raison}"));
            }
            rapport.enregistrements += lot.enregistrements;
            // Démo : coût d'origine du snapshot rejoué (affiché à part, rien de nouveau payé).
            if source.payante() || *code == ChoixSource::Demo {
                rapport.cout_estime_usd += estimer_cout(lot.enregistrements, self.tarif_pour_mille_usd);
            }
            rapport.erreurs.extend(lot.illisibles);
            rapport.hors_annonces += lot.hors_annonces;
            rapport.closes += lot.closes;
            rapport.credits += lot.credits;
            if lot.credits > 0 {
                *rapport
                    .credits_par_source
                    .entry(code.code().to_string())
                    .or_default() += lot.credits;
            }
            offres.extend(lot.offres);
        }
        let recues = offres.len();
        let gardees = self.filtrer(offres, recherche.as_ref(), filtre_a_la_source, &mut rapport);
        self.ranger(gardees, &mut rapport).await?;
        if recues > 0 && rapport.sans_texte as usize == recues {
            rapport.erreurs.insert(
                0,
                format!("aucune offre exploitable ({recues} reçues, toutes sans texte)"),
            );
        }
        let toutes_en_echec = rapport.enregistrements == 0
            && recues == 0
            && !rapport.erreurs.is_empty()
            && rapport.hors_annonces == 0
            && rapport.closes == 0;
        rapport.reussie = !(recues > 0 && rapport.sans_texte as usize == recues)
            && !toutes_en_echec
            && !(interrompue && recues == 0);
        rapport.bilan = bilan_collecte(&fait(&rapport, None));
        if let (true, Some(id)) = (rapport.reussie, demande.recherche_id.as_deref()) {
            crate::recherches::Recherches::new(self.depot.clone())
                .marquer_lancee(id)
                .await?;
        }
        self.clore(rapport).await
    }

    /// Filtre local (démo) puis filtre de contrat après coup ; refus visible des offres sans texte.
    fn filtrer(
        &self,
        offres: Vec<OffreBrute>,
        recherche: Option<&Recherche>,
        filtre_a_la_source: bool,
        rapport: &mut RapportCollecte,
    ) -> Vec<OffreBrute> {
        let mut gardees = Vec::new();
        for brute in offres {
            if let Err(e) = brute.valider() {
                if e == ErreurDomaine::TexteVide {
                    rapport.sans_texte += 1;
                }
                rapport.erreurs.push(format!("« {} » refusée : {e}", brute.titre));
                continue;
            }
            if let Some(r) = recherche {
                if !filtre_a_la_source && !r.correspond(&brute) {
                    rapport.hors_recherche += 1;
                    continue;
                }
                if filtre_a_la_source && !r.lieu_accepte(&brute) {
                    rapport.hors_lieu += 1;
                }
                if !r.contrat_accepte(&brute) {
                    rapport.ecartees_apres_coup += 1;
                    continue;
                }
                if !filtre_a_la_source && gardees.len() >= r.nombre as usize {
                    rapport.hors_recherche += 1;
                    continue;
                }
            }
            gardees.push(brute);
        }
        gardees
    }

    async fn ranger(&self, offres: Vec<OffreBrute>, rapport: &mut RapportCollecte) -> Resultat<()> {
        let profil = self.depot.profil().await?;
        let criteres = self.depot.criteres().await?;
        let jour = aujourd_hui();
        for brute in offres {
            rapport.trouvees += 1;
            let offre = match self.depot.offre(&brute.id()).await? {
                Some(mut existante) => {
                    existante.brute = brute;
                    crate::tri::retrier(existante, profil.as_ref(), &criteres)
                }
                None => {
                    rapport.nouvelles += 1;
                    nouvelle_offre(brute, profil.as_ref(), &criteres, &jour)
                }
            };
            self.depot.enregistrer_offre(&offre).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cout_vingt_offres() {
        assert!((estimer_cout(20, 1.5) - 0.03).abs() < 1e-9);
    }

    #[test]
    fn bilans() {
        let mut r = RapportCollecte::default();
        assert!(bilan_collecte(&fait(&r, None)).contains("Aucune offre"));
        r.hors_recherche = 3;
        assert!(bilan_collecte(&fait(&r, None)).contains("écartés"));
        r.trouvees = 2;
        assert_eq!(bilan_collecte(&fait(&r, None)), "2 retenues, aucune nouvelle.");
    }
}
