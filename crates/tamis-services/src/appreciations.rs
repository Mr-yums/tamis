//! Enregistrement d'une appréciation d'agent, après passage de la porte,
//! et rangement de la carte selon le verdict calculé.

use std::sync::Arc;

use tamis_domaine::porte::verifier;
use tamis_domaine::{Appreciation, AppreciationProposee, Auteur, Colonne, Verdict};

use crate::acteur::{Acteur, Evenement};
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::{compter, Nom, Phrase};
use crate::horloge::horodatage;
use crate::ports::Depot;

/// Service des appréciations.
#[derive(Clone)]
pub struct Appreciations {
    depot: Arc<dyn Depot>,
}

/// Libellé lisible d'un verdict.
#[must_use]
pub fn libelle_verdict(v: Verdict) -> &'static str {
    match v {
        Verdict::Gardee => "gardée",
        Verdict::AVerifier => "à vérifier",
        Verdict::Ecartee => "écartée",
    }
}

impl Appreciations {
    /// Crée le service.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>) -> Self {
        Self { depot }
    }

    /// Vérifie et enregistre l'appréciation d'une offre, puis range la carte (sauf si l'humain l'a
    /// déjà déplacée à la main).
    pub async fn enregistrer(
        &self,
        offre_id: &str,
        proposee: &AppreciationProposee,
        acteur: &Acteur,
    ) -> Resultat<Appreciation> {
        let profil = self
            .depot
            .profil()
            .await?
            .ok_or_else(|| ErreurService::Refus("aucun CV importé : importe d'abord ton CV".into()))?;
        let mut offre = self
            .depot
            .offre(offre_id)
            .await?
            .ok_or_else(|| ErreurService::Introuvable(format!("offre {offre_id}")))?;
        let auteur = match acteur {
            Acteur::Agent(nom) => Auteur::Agent(nom.clone()),
            Acteur::Humain | Acteur::Systeme => Auteur::Humain,
        };
        let appreciation = verifier(proposee, &offre.brute.texte, &profil.texte, auteur, horodatage())?;
        let rangeable = matches!(
            offre.colonne,
            Colonne::ALire | Colonne::Ecartees | Colonne::Gardees
        );
        // Une offre écartée par le pré-filtre (critères du candidat) reste écartée : l'appréciation est
        // gardée pour information, elle ne la remonte jamais dans « À lire » ni « Gardées ».
        let hors_criteres = !offre.prefiltre.passe && offre.colonne == Colonne::Ecartees;
        if rangeable && !offre.deplacee_par_humain && !hors_criteres {
            offre.colonne = match appreciation.verdict {
                Verdict::Gardee => Colonne::Gardees,
                Verdict::AVerifier => Colonne::ALire,
                Verdict::Ecartee => Colonne::Ecartees,
            };
        }
        offre.appreciation = Some(appreciation.clone());
        self.depot.enregistrer_offre(&offre).await?;
        let (ok, manque, doute) = appreciation.bilan();
        self.depot
            .noter(&Evenement::new(
                acteur,
                Phrase::passe(
                    acteur,
                    &format!(
                        "évalué « {} » : {} ({}, {}, {})",
                        offre.brute.titre,
                        libelle_verdict(appreciation.verdict),
                        compter(ok as u64, Nom::f("exigence couverte", "exigences couvertes")),
                        compter(manque as u64, Nom::m("manque", "manques")),
                        compter(doute as u64, Nom::m("point à vérifier", "points à vérifier")),
                    ),
                ),
                Some(&offre.id),
            ))
            .await?;
        Ok(appreciation)
    }
}
