//! Brouillons de candidature : enregistrement (agent ou humain) derrière la porte de la rédaction,
//! suppression. Le dépôt IMAP est dans `depot.rs`, la voie « IA de l'abonné + connecteur Gmail » dans
//! `gmail_ia.rs`. Aucun envoi n'existe ici.

mod depot;
mod export;
mod gmail_ia;

pub use export::{reference_fichier, CvExporte, ExportCv};
pub use gmail_ia::{PaquetGmail, PieceJointe};

use std::sync::Arc;

use tamis_domaine::redaction::{controler, Controle, Sources};
use tamis_domaine::{Brouillon, BrouillonPropose, Colonne, Offre, Profil};

use crate::acteur::{Acteur, Evenement};
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::{compter, Nom, Phrase};
use crate::horloge::horodatage;
use crate::ports::Depot;
use crate::reglages::Reglages;
use crate::verrou::Verrou;

/// Service des brouillons.
#[derive(Clone)]
pub struct Brouillons {
    pub(crate) depot: Arc<dyn Depot>,
    pub(crate) reglages: Reglages,
    depot_en_cours: Verrou,
}

/// Ce que devient la suppression d'un brouillon.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Suppression {
    /// Message clair pour l'humain.
    pub message: String,
    /// Le brouillon avait été déposé dans la boîte (il y reste).
    pub etait_depose: bool,
}

/// Nom de fichier sûr pour la pièce jointe (`md` ou `pdf`).
pub(crate) fn nom_fichier(nom: &str, extension: &str) -> String {
    let propre: String = nom
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    format!("CV-{}.{extension}", propre.trim_matches('-'))
}

/// Contrôle de la porte de la rédaction.
fn porte(contenu: &BrouillonPropose, offre: &Offre, profil: &Profil) -> Controle {
    let sources = Sources {
        cv: &profil.texte,
        offre: &offre.brute.texte,
        entreprise: &offre.brute.entreprise,
        titre: &offre.brute.titre,
    };
    controler(contenu, &sources)
}

impl Brouillons {
    /// Crée le service.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>, reglages: Reglages) -> Self {
        Self {
            depot,
            reglages,
            depot_en_cours: Verrou::default(),
        }
    }

    /// Description de la boîte branchée et vrai si c'est une vraie messagerie.
    pub async fn boite(&self) -> Resultat<(String, bool)> {
        Ok(match self.reglages.boite().await? {
            Some(b) => (b.description(), b.reelle()),
            // Sans IMAP, la voie par défaut reste ouverte : l'IA du candidat (ou « Ouvrir dans Gmail »).
            None => ("Gmail : par ton IA".into(), false),
        })
    }

    /// Tous les brouillons.
    pub async fn tous(&self) -> Resultat<Vec<Brouillon>> {
        Ok(self.depot.brouillons().await?)
    }

    /// Supprime le brouillon d'une offre (HUMAIN seulement). La carte « Brouillon prêt » revient en
    /// « Gardées ». Un brouillon déjà déposé reste dans la boîte : on le dit clairement.
    pub async fn supprimer(&self, offre_id: &str, acteur: &Acteur) -> Resultat<Suppression> {
        if *acteur != Acteur::Humain {
            return Err(ErreurService::Refus(
                "la suppression d'un document reste humaine".into(),
            ));
        }
        let brouillon = self
            .depot
            .brouillon(offre_id)
            .await?
            .ok_or_else(|| ErreurService::Introuvable(format!("brouillon de l'offre {offre_id}")))?;
        self.depot.supprimer_brouillon(offre_id).await?;
        let mut titre = offre_id.to_string();
        if let Some(mut offre) = self.depot.offre(offre_id).await? {
            titre.clone_from(&offre.brute.titre);
            offre.a_brouillon = false;
            if offre.colonne == Colonne::BrouillonPret {
                offre.colonne = Colonne::Gardees;
            }
            self.depot.enregistrer_offre(&offre).await?;
        }
        let etait_depose = brouillon.depose_le.is_some();
        let message = if etait_depose {
            format!(
                "Brouillon supprimé de Tamis. Il reste dans « {} » de ta messagerie : supprime-le là-bas si tu n'en veux plus.",
                brouillon.dossier.as_deref().unwrap_or("Brouillons")
            )
        } else {
            "Brouillon supprimé (CV adapté et lettre).".to_string()
        };
        let phrase = Phrase::passe(acteur, &format!("supprimé le brouillon pour « {titre} »"));
        self.noter(acteur, phrase, offre_id).await?;
        Ok(Suppression {
            message,
            etait_depose,
        })
    }

    /// Brouillon d'une offre.
    pub async fn lire(&self, offre_id: &str) -> Resultat<Option<Brouillon>> {
        Ok(self.depot.brouillon(offre_id).await?)
    }

    pub(crate) async fn noter(&self, acteur: &Acteur, phrase: Phrase, offre_id: &str) -> Resultat<()> {
        self.depot
            .noter(&Evenement::new(acteur, phrase, Some(offre_id)))
            .await?;
        Ok(())
    }

    /// Enregistre (ou remplace) le brouillon d'une offre ; la carte passe en « Brouillon prêt ».
    pub async fn enregistrer(
        &self,
        offre_id: &str,
        propose: BrouillonPropose,
        acteur: &Acteur,
    ) -> Resultat<Brouillon> {
        let profil = self
            .depot
            .profil()
            .await?
            .ok_or_else(|| ErreurService::Refus("aucun CV importé".into()))?;
        let mut offre = self
            .depot
            .offre(offre_id)
            .await?
            .ok_or_else(|| ErreurService::Introuvable(format!("offre {offre_id}")))?;
        if offre.colonne == Colonne::Ecartees && *acteur != Acteur::Humain {
            return Err(ErreurService::Refus(
                "offre écartée : l'agent ne prépare pas de brouillon sans que le candidat la repêche".into(),
            ));
        }
        let contenu = propose.valider()?;
        let controle = porte(&contenu, &offre, &profil);
        if !controle.accepte() && *acteur != Acteur::Humain {
            let problemes = controle.refus();
            let phrase = Phrase::passe(
                acteur,
                &format!(
                    "proposé un brouillon pour « {} », refusé par la porte ({})",
                    offre.brute.titre,
                    compter(problemes.len() as u64, Nom::m("problème", "problèmes"))
                ),
            );
            self.noter(acteur, phrase, offre_id).await?;
            return Err(ErreurService::Refus(format!(
                "la porte de Tamis refuse ce brouillon, réécris-le : {}",
                problemes.join(" ")
            )));
        }
        // Pour le candidat, la porte n'est qu'un avis : il reste maître de son texte.
        let mut alertes = contenu.controler(&profil);
        for p in controle.problemes {
            if !alertes.contains(&p) {
                alertes.push(p);
            }
        }
        // Un brouillon modifié après son dépôt doit être redéposé : on n'affiche plus « déposé ».
        let precedent = self
            .depot
            .brouillon(offre_id)
            .await?
            .filter(|b| b.contenu == contenu);
        let brouillon = Brouillon {
            offre_id: offre_id.to_string(),
            contenu,
            alertes,
            auteur: acteur.libelle(),
            maj: horodatage(),
            depose_le: precedent.as_ref().and_then(|b| b.depose_le.clone()),
            dossier: precedent.as_ref().and_then(|b| b.dossier.clone()),
            voie: precedent.and_then(|b| b.voie),
        };
        self.depot.enregistrer_brouillon(&brouillon).await?;
        if matches!(
            offre.colonne,
            Colonne::ALire | Colonne::Gardees | Colonne::Ecartees
        ) {
            offre.colonne = Colonne::BrouillonPret;
        }
        offre.a_brouillon = true;
        self.depot.enregistrer_offre(&offre).await?;
        let alertes = match brouillon.alertes.len() {
            0 => "sans alerte".to_string(),
            n => format!("avec {}", compter(n as u64, Nom::f("alerte", "alertes"))),
        };
        let phrase = Phrase::passe(
            acteur,
            &format!("préparé un brouillon pour « {} », {alertes}", offre.brute.titre),
        );
        self.noter(acteur, phrase, offre_id).await?;
        Ok(brouillon)
    }
}

#[cfg(test)]
mod tests {
    use super::nom_fichier;

    #[test]
    fn nom_de_piece_jointe_sur() {
        assert_eq!(nom_fichier("Inès Garnier", "md"), "CV-Inès-Garnier.md");
        assert_eq!(nom_fichier("../x", "pdf"), "CV-x.pdf");
    }
}
