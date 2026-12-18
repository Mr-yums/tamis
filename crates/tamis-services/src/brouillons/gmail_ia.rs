//! Voie par défaut vers Gmail : l'IA du candidat (Claude avec son connecteur Gmail officiel) crée le
//! brouillon ; Tamis lui donne tout le nécessaire (destinataire, objet, corps, CV en pièce jointe) et
//! note le brouillon « dans Gmail » quand elle confirme. Tamis n'a aucun accès à Gmail ici : rien
//! n'est jamais envoyé.

use serde::Serialize;
use tamis_domaine::pdf::markdown_en_pdf;
use tamis_domaine::{Brouillon, Colonne, Genre, VoieGmail};

use super::{nom_fichier, Brouillons};
use crate::acteur::Acteur;
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::Phrase;
use crate::horloge::{horodatage, lisible};

/// Ce qu'il faut pour créer le brouillon dans Gmail.
#[derive(Debug, Clone, Serialize)]
pub struct PaquetGmail {
    /// Offre concernée.
    pub offre_id: String,
    /// Lettre (Emploi) ou message (Freelance).
    pub genre: Genre,
    /// Destinataire, si l'offre en donne un (sinon le candidat le complète dans Gmail).
    pub destinataire: Option<String>,
    /// Objet.
    pub objet: String,
    /// Corps du courriel : la lettre ou le message, tels quels.
    pub corps: String,
    /// Nom du fichier CV à joindre (aucun pour un message sans CV).
    pub fichier_cv: Option<String>,
    /// Déjà créé dans Gmail : quand et comment (pour ne pas créer un doublon).
    pub deja_dans_gmail: Option<String>,
}

/// Une pièce jointe prête à transmettre.
#[derive(Debug, Clone)]
pub struct PieceJointe {
    /// Nom du fichier.
    pub nom: String,
    /// Type MIME.
    pub mime: &'static str,
    /// Contenu.
    pub octets: Vec<u8>,
}

impl Brouillons {
    async fn brouillon_requis(&self, offre_id: &str) -> Resultat<Brouillon> {
        self.depot
            .brouillon(offre_id)
            .await?
            .ok_or_else(|| ErreurService::Introuvable(format!("brouillon de l'offre {offre_id}")))
    }

    async fn nom_candidat(&self) -> Resultat<String> {
        Ok(self
            .depot
            .profil()
            .await?
            .map_or_else(|| "candidat".to_string(), |p| p.nom))
    }

    /// Tout ce qu'il faut à l'IA (ou au candidat) pour créer le brouillon dans Gmail.
    pub async fn paquet_gmail(&self, offre_id: &str) -> Resultat<PaquetGmail> {
        let b = self.brouillon_requis(offre_id).await?;
        let avec_cv = !b.contenu.cv_adapte.trim().is_empty();
        let nom = self.nom_candidat().await?;
        Ok(PaquetGmail {
            offre_id: offre_id.to_string(),
            genre: b.contenu.genre,
            destinataire: b.contenu.destinataire.clone(),
            objet: b.contenu.objet.clone(),
            corps: b.contenu.lettre.clone(),
            fichier_cv: avec_cv.then(|| nom_fichier(&nom, "pdf")),
            deja_dans_gmail: b.depose_le.as_deref().map(|le| {
                format!(
                    "déjà dans « {} » depuis le {}",
                    b.dossier.as_deref().unwrap_or("Brouillons"),
                    lisible(le)
                )
            }),
        })
    }

    /// Le CV adapté du brouillon, en PDF (`pdf`) ou en Markdown (`md`).
    pub async fn piece_jointe(&self, offre_id: &str, format: &str) -> Resultat<PieceJointe> {
        let b = self.brouillon_requis(offre_id).await?;
        if b.contenu.cv_adapte.trim().is_empty() {
            return Err(ErreurService::Refus(
                "ce brouillon n'a pas de CV à joindre".into(),
            ));
        }
        let nom = self.nom_candidat().await?;
        Ok(match format {
            "md" | "markdown" => PieceJointe {
                nom: nom_fichier(&nom, "md"),
                mime: "text/markdown; charset=utf-8",
                octets: b.contenu.cv_adapte.into_bytes(),
            },
            "pdf" => PieceJointe {
                nom: nom_fichier(&nom, "pdf"),
                mime: "application/pdf",
                octets: markdown_en_pdf(&format!("CV - {nom}"), &b.contenu.cv_adapte),
            },
            _ => return Err(ErreurService::Refus("format attendu : pdf ou md".into())),
        })
    }

    /// Note que le brouillon est dans Gmail (créé par l'IA du candidat, ou ouvert par lui depuis Tamis).
    /// La carte passe en « Brouillon prêt ». Rien n'est envoyé.
    pub async fn confirmer_gmail(
        &self,
        offre_id: &str,
        acteur: &Acteur,
        voie: VoieGmail,
    ) -> Resultat<Brouillon> {
        let mut b = self.brouillon_requis(offre_id).await?;
        let permise = match acteur {
            Acteur::Humain => voie == VoieGmail::Manuelle,
            Acteur::Agent(_) => matches!(voie, VoieGmail::IaAvecCv | VoieGmail::IaSansCv),
            Acteur::Systeme => false,
        };
        if !permise {
            return Err(ErreurService::Refus(
                "cette confirmation ne correspond pas à qui l'envoie".into(),
            ));
        }
        b.depose_le = Some(horodatage());
        b.dossier = Some(voie.libelle().to_string());
        b.voie = Some(voie);
        self.depot.enregistrer_brouillon(&b).await?;
        let mut titre = offre_id.to_string();
        if let Some(mut offre) = self.depot.offre(offre_id).await? {
            titre.clone_from(&offre.brute.titre);
            if offre.colonne != Colonne::Envoyee {
                offre.colonne = Colonne::BrouillonPret;
            }
            self.depot.enregistrer_offre(&offre).await?;
        }
        let comment = match voie {
            VoieGmail::IaAvecCv => "créé le brouillon dans Gmail, CV joint",
            VoieGmail::IaSansCv => "créé le brouillon dans Gmail, CV à joindre à la main",
            _ => "ouvert le brouillon dans Gmail",
        };
        let phrase = Phrase::passe(
            acteur,
            &format!("{comment} pour « {titre} ». Rien n'a été envoyé"),
        );
        self.noter(acteur, phrase, offre_id).await?;
        Ok(b)
    }
}
