//! Le tableau : lister et déplacer les cartes. Règle de sécurité : seul
//! l'humain peut marquer une candidature « envoyée ».

use std::sync::Arc;

use tamis_domaine::{Colonne, Offre};

use crate::acteur::{Acteur, Evenement};
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::Phrase;
use crate::ports::Depot;

/// Service du tableau.
#[derive(Clone)]
pub struct Tableau {
    depot: Arc<dyn Depot>,
}

/// Libellé lisible d'une colonne.
#[must_use]
pub fn libelle_colonne(c: Colonne) -> &'static str {
    match c {
        Colonne::ALire => "À lire",
        Colonne::Gardees => "Gardées",
        Colonne::BrouillonPret => "Brouillon prêt",
        Colonne::Envoyee => "Envoyée (par toi)",
        Colonne::Ecartees => "Écartées",
    }
}

impl Tableau {
    /// Crée le service.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>) -> Self {
        Self { depot }
    }

    /// Offres d'une colonne (ou toutes).
    pub async fn lister(&self, colonne: Option<Colonne>) -> Resultat<Vec<Offre>> {
        let offres = self.depot.offres().await?;
        Ok(offres
            .into_iter()
            .filter(|o| colonne.is_none_or(|c| o.colonne == c))
            .collect())
    }

    /// Une offre.
    pub async fn offre(&self, id: &str) -> Resultat<Offre> {
        self.depot
            .offre(id)
            .await?
            .ok_or_else(|| ErreurService::Introuvable(format!("offre {id}")))
    }

    /// Déplace une carte.
    pub async fn deplacer(&self, id: &str, colonne: Colonne, acteur: &Acteur) -> Resultat<Offre> {
        if colonne.reservee_a_l_humain() && *acteur != Acteur::Humain {
            return Err(ErreurService::Refus(
                "seul le candidat marque une candidature « envoyée » : l'agent n'envoie rien".into(),
            ));
        }
        let mut offre = self.offre(id).await?;
        if colonne == Colonne::BrouillonPret && !offre.a_brouillon {
            return Err(ErreurService::Refus("aucun brouillon pour cette offre".into()));
        }
        let avant = offre.colonne;
        offre.colonne = colonne;
        if *acteur == Acteur::Humain {
            offre.deplacee_par_humain = true;
        }
        self.depot.enregistrer_offre(&offre).await?;
        self.depot
            .noter(&Evenement::new(
                acteur,
                Phrase::passe(
                    acteur,
                    &format!(
                        "déplacé « {} » de « {} » vers « {} »",
                        offre.brute.titre,
                        libelle_colonne(avant),
                        libelle_colonne(colonne)
                    ),
                ),
                Some(&offre.id),
            ))
            .await?;
        Ok(offre)
    }
}
