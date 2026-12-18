//! Rédaction sans IA et bibliothèque des messages types (mode Freelance). La bibliothèque est un
//! réglage du candidat (lui seul la modifie) ; un modèle rempli ne contient que ce que Tamis sait
//! (intitulé, entreprise, besoin et apport de l'appréciation, nom) : le reste est « [À compléter] ».

use std::sync::Arc;

use serde_json::Value;
use tamis_domaine::redaction::{
    lettre_de_base, modeles_par_defaut, remplir, Contexte, ModeleMessage, AUTEUR_MODELE,
};
use tamis_domaine::{Brouillon, BrouillonPropose, Genre, Mode, Offre};

use crate::acteur::Acteur;
use crate::brouillons::Brouillons;
use crate::erreur::{ErreurService, Resultat};
use crate::ports::Depot;

/// Clé du réglage qui garde la bibliothèque.
const CLE: &str = "messages_types";
/// Taille maximale de la bibliothèque.
const MAX_MODELES: usize = 20;

/// Service de rédaction.
#[derive(Clone)]
pub struct Redaction {
    depot: Arc<dyn Depot>,
    brouillons: Brouillons,
}

fn humain(acteur: &Acteur) -> Resultat<()> {
    if *acteur == Acteur::Humain {
        Ok(())
    } else {
        Err(ErreurService::Refus(
            "la bibliothèque de messages types se modifie dans Tamis, par le candidat".into(),
        ))
    }
}

fn stockage(e: &serde_json::Error) -> ErreurService {
    ErreurService::Stockage(e.to_string())
}

impl Redaction {
    /// Crée le service.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>, brouillons: Brouillons) -> Self {
        Self { depot, brouillons }
    }

    /// Bibliothèque des messages types (celle de départ tant que le candidat n'y a pas touché).
    pub async fn messages_types(&self) -> Resultat<Vec<ModeleMessage>> {
        match self.depot.valeur(CLE).await? {
            Some(v) => serde_json::from_value(v).map_err(|e| stockage(&e)),
            None => Ok(modeles_par_defaut()),
        }
    }

    async fn ecrire(&self, modeles: &[ModeleMessage]) -> Resultat<()> {
        let v: Value = serde_json::to_value(modeles).map_err(|e| stockage(&e))?;
        Ok(self.depot.ecrire_valeur(CLE, &v).await?)
    }

    /// Ajoute ou remplace un message type (même identifiant). Candidat seulement.
    pub async fn enregistrer_message_type(
        &self,
        modele: ModeleMessage,
        acteur: &Acteur,
    ) -> Resultat<Vec<ModeleMessage>> {
        humain(acteur)?;
        let modele = modele.valider()?;
        let mut modeles = self.messages_types().await?;
        if let Some(m) = modeles.iter_mut().find(|m| m.id == modele.id) {
            *m = modele;
        } else if modeles.len() >= MAX_MODELES {
            return Err(ErreurService::Refus(format!(
                "{MAX_MODELES} messages types au plus"
            )));
        } else {
            modeles.push(modele);
        }
        self.ecrire(&modeles).await?;
        Ok(modeles)
    }

    /// Retire un message type. Candidat seulement.
    pub async fn supprimer_message_type(&self, id: &str, acteur: &Acteur) -> Resultat<Vec<ModeleMessage>> {
        humain(acteur)?;
        let mut modeles = self.messages_types().await?;
        let avant = modeles.len();
        modeles.retain(|m| m.id != id);
        if modeles.len() == avant {
            return Err(ErreurService::Introuvable(format!("message type {id}")));
        }
        self.ecrire(&modeles).await?;
        Ok(modeles)
    }

    async fn offre(&self, offre_id: &str) -> Resultat<Offre> {
        self.depot
            .offre(offre_id)
            .await?
            .ok_or_else(|| ErreurService::Introuvable(format!("offre {offre_id}")))
    }

    /// Ce que Tamis sait pour remplir un message type sur cette offre.
    pub async fn contexte(&self, offre_id: &str) -> Resultat<Contexte> {
        let offre = self.offre(offre_id).await?;
        let nom = self.depot.profil().await?.map(|p| p.nom).unwrap_or_default();
        let (besoin, apport) = offre
            .appreciation
            .as_ref()
            .map_or((None, None), |a| (Some(a.besoin.clone()), Some(a.apport.clone())));
        Ok(Contexte {
            poste: offre.brute.titre,
            entreprise: offre.brute.entreprise,
            besoin,
            apport,
            nom,
        })
    }

    /// Brouillon de départ sans IA : lettre de base + CV d'origine, ou message type rempli. Sans `genre`,
    /// le mode du candidat décide (Emploi → lettre, Freelance → message) ; un `modele_id` vaut message.
    /// Étiqueté « modèle de base (sans IA) ».
    pub async fn modele_de_base(
        &self,
        offre_id: &str,
        genre: Option<Genre>,
        modele_id: Option<&str>,
        acteur: &Acteur,
    ) -> Resultat<Brouillon> {
        humain(acteur)?;
        let offre = self.offre(offre_id).await?;
        let profil = self
            .depot
            .profil()
            .await?
            .ok_or_else(|| ErreurService::Refus("aucun CV importé".into()))?;
        let lettre = match (genre, modele_id) {
            (_, Some(_)) => false,
            (Some(g), None) => g == Genre::Lettre,
            (None, None) => self.depot.criteres().await?.mode == Mode::Emploi,
        };
        let propose = match (lettre, modele_id) {
            (true, _) => lettre_de_base(
                &offre.brute.titre,
                &offre.brute.entreprise,
                &offre.brute.texte,
                &profil,
            ),
            (false, choisi) => {
                let modeles = self.messages_types().await?;
                let modele = match choisi {
                    Some(id) => modeles.iter().find(|m| m.id == id),
                    None => modeles.first(),
                }
                .ok_or_else(|| ErreurService::Introuvable("message type".into()))?;
                let contexte = self.contexte(offre_id).await?;
                let ancien = self.brouillons.lire(offre_id).await?;
                BrouillonPropose {
                    genre: Genre::Message,
                    modele: Some(modele.id.clone()),
                    objet: remplir(
                        &ModeleMessage {
                            corps: modele.objet.clone(),
                            ..modele.clone()
                        },
                        &contexte,
                    ),
                    destinataire: ancien.as_ref().and_then(|b| b.contenu.destinataire.clone()),
                    lettre: remplir(modele, &contexte),
                    ..BrouillonPropose::default()
                }
            }
        };
        let mut b = self.brouillons.enregistrer(offre_id, propose, acteur).await?;
        b.auteur = AUTEUR_MODELE.to_string();
        self.depot.enregistrer_brouillon(&b).await?;
        Ok(b)
    }
}
