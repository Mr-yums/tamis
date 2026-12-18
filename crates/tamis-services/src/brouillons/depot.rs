//! Dépôt IMAP du brouillon dans le dossier Brouillons de la boîte (option avancée, mot de passe
//! d'application). N'envoie rien.

use tamis_domaine::{Brouillon, Genre, VoieGmail};

use super::{nom_fichier, Brouillons};
use crate::acteur::Acteur;
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::Phrase;
use crate::horloge::{horodatage, lisible};
use crate::ports::MessageBrouillon;

impl Brouillons {
    /// Dépose le brouillon dans le dossier Brouillons de la boîte. N'envoie rien.
    ///
    /// Un brouillon déjà déposé (contenu inchangé) n'est redéposé que si l'humain le confirme
    /// (`redeposer`) : sinon Gmail contiendrait deux brouillons identiques. Un agent ne redépose jamais.
    /// Un seul dépôt à la fois (double clic).
    pub async fn deposer(&self, offre_id: &str, acteur: &Acteur, redeposer: bool) -> Resultat<Brouillon> {
        let _jeton = self.depot_en_cours.prendre().ok_or_else(|| {
            ErreurService::Refus("un dépôt dans la boîte est déjà en cours : attends sa fin".into())
        })?;
        let mut brouillon = self
            .depot
            .brouillon(offre_id)
            .await?
            .ok_or_else(|| ErreurService::Introuvable(format!("brouillon de l'offre {offre_id}")))?;
        if let Some(le) = brouillon.depose_le.as_deref() {
            let ou = brouillon.dossier.as_deref().unwrap_or("Brouillons");
            let deja = format!("ce brouillon est déjà dans « {ou} » depuis le {}", lisible(le));
            if *acteur != Acteur::Humain {
                return Err(ErreurService::Refus(format!(
                    "{deja} : l'agent ne le redépose pas, le candidat décide"
                )));
            }
            if !redeposer {
                return Err(ErreurService::ConfirmationRequise(format!(
                    "{deja} ; un nouveau dépôt créera un second brouillon dans la boîte"
                )));
            }
        }
        let profil = self.depot.profil().await?;
        let nom = profil.map_or_else(|| "candidat".to_string(), |p| p.nom);
        let message = MessageBrouillon {
            destinataire: brouillon.contenu.destinataire.clone(),
            objet: brouillon.contenu.objet.clone(),
            corps: brouillon.contenu.lettre.clone(),
            piece_jointe: (brouillon.contenu.genre == Genre::Lettre
                || !brouillon.contenu.cv_adapte.is_empty())
            .then(|| (nom_fichier(&nom, "md"), brouillon.contenu.cv_adapte.clone())),
        };
        let boite = self.reglages.boite().await?.ok_or_else(|| {
            ErreurService::Boite("Gmail n'est pas configuré : ouvre Réglages › Gmail".into())
        })?;
        let depot = boite
            .deposer_brouillon(&message)
            .await
            .map_err(|e| ErreurService::Boite(e.0))?;
        brouillon.depose_le = Some(horodatage());
        brouillon.dossier = Some(depot.dossier.clone());
        brouillon.voie = Some(VoieGmail::Imap);
        self.depot.enregistrer_brouillon(&brouillon).await?;
        let phrase = Phrase::passe(
            acteur,
            &format!(
                "déposé le brouillon dans « {} » ({}). Rien n'a été envoyé",
                depot.dossier,
                boite.description()
            ),
        );
        self.noter(acteur, phrase, offre_id).await?;
        Ok(brouillon)
    }
}
