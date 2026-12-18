//! Réglages : clé Bright Data, compte Gmail, plafonds de collecte. Les secrets passent par le
//! `Coffre` (chiffré) ; les variables d'environnement restent un secours pour les développeurs et
//! l'écran dit d'où vient chaque valeur. Aucun secret ne sort de ce service, sauf vers un adaptateur
//! au moment de l'appel.

use std::sync::Arc;

use serde::Serialize;
use serde_json::{json, Value};

use crate::acteur::{Acteur, Evenement};
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::Phrase;
use crate::ports::{Boite, Coffre, Connecteurs, Depot, LectureSecret, SourceOffres, Verification};
use crate::secret::Secret;

mod formats;
mod plafonds;
mod sources;
mod web;

pub use plafonds::Plafonds;

use formats::{format_adresse, format_cle_brightdata, mot_de_passe_application};

pub(super) const CLE_BRIGHTDATA: &str = "brightdata.cle";
const CLE_GMAIL: &str = "gmail.mot_de_passe";
const ADRESSE_GMAIL: &str = "gmail.adresse";

/// Seul jeu de données pris en charge aujourd'hui.
pub const JEU_GLASSDOOR: &str = "glassdoor";

/// Valeurs de secours lues dans l'environnement (développeurs).
#[derive(Debug, Clone, Default)]
pub struct Secours {
    /// Clé Bright Data.
    pub brightdata_cle: Option<Secret>,
    /// Adresse Gmail.
    pub gmail_adresse: Option<String>,
    /// Mot de passe d'application Gmail.
    pub gmail_mot_de_passe: Option<Secret>,
}

/// D'où vient une valeur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// Saisie dans l'écran Réglages (chiffrée dans le volume).
    Reglages,
    /// Variable d'environnement (secours développeur).
    Environnement,
    /// Rien de configuré.
    Absente,
}

/// État affichable d'un secret : JAMAIS la valeur.
#[derive(Debug, Clone, Serialize)]
pub struct EtatSecret {
    /// Un secret utilisable existe.
    pub present: bool,
    /// Provenance.
    pub provenance: Provenance,
    /// « •••• abcd ».
    pub masque: Option<String>,
    /// Faux si un secret est stocké mais indéchiffrable (à ressaisir).
    pub lisible: bool,
}

/// Service des réglages.
#[derive(Clone)]
pub struct Reglages {
    depot: Arc<dyn Depot>,
    coffre: Arc<dyn Coffre>,
    connecteurs: Arc<dyn Connecteurs>,
    secours: Secours,
}

impl Reglages {
    /// Crée le service.
    #[must_use]
    pub fn new(
        depot: Arc<dyn Depot>,
        coffre: Arc<dyn Coffre>,
        connecteurs: Arc<dyn Connecteurs>,
        secours: Secours,
    ) -> Self {
        Self {
            depot,
            coffre,
            connecteurs,
            secours,
        }
    }

    async fn noter(&self, acteur: &Acteur, participe: &str) -> Resultat<()> {
        self.depot
            .noter(&Evenement::new(acteur, Phrase::passe(acteur, participe), None))
            .await?;
        Ok(())
    }

    /// Secret effectif : réglages d'abord, environnement en secours.
    async fn secret(&self, nom: &str, secours: Option<&Secret>) -> Resultat<(Option<Secret>, EtatSecret)> {
        match self.coffre.lire(nom).await? {
            LectureSecret::Present(s) => {
                let etat = EtatSecret {
                    present: true,
                    provenance: Provenance::Reglages,
                    masque: Some(s.masque()),
                    lisible: true,
                };
                Ok((Some(s), etat))
            }
            lecture => {
                let lisible = !matches!(lecture, LectureSecret::Illisible);
                let s = secours.filter(|s| !s.est_vide()).cloned();
                let etat = EtatSecret {
                    present: s.is_some(),
                    provenance: if s.is_some() {
                        Provenance::Environnement
                    } else {
                        Provenance::Absente
                    },
                    masque: s.as_ref().map(Secret::masque),
                    lisible,
                };
                Ok((s, etat))
            }
        }
    }

    async fn adresse_gmail(&self) -> Resultat<(Option<String>, Provenance)> {
        if let Some(Value::String(a)) = self.depot.valeur(ADRESSE_GMAIL).await? {
            return Ok((Some(a), Provenance::Reglages));
        }
        Ok(match &self.secours.gmail_adresse {
            Some(a) => (Some(a.clone()), Provenance::Environnement),
            None => (None, Provenance::Absente),
        })
    }

    /// État complet pour l'écran Réglages : aucune valeur secrète.
    pub async fn etat(&self) -> Resultat<Value> {
        let (_, cle) = self
            .secret(CLE_BRIGHTDATA, self.secours.brightdata_cle.as_ref())
            .await?;
        let (_, mdp) = self
            .secret(CLE_GMAIL, self.secours.gmail_mot_de_passe.as_ref())
            .await?;
        let (adresse, provenance_adresse) = self.adresse_gmail().await?;
        let plafonds = self.plafonds().await?;
        Ok(json!({
            "brightdata": {"cle": cle, "jeu": JEU_GLASSDOOR, "zone": self.zone().await?},
            "sources": self.etat_sources().await?,
            "credits": self.etat_credits().await?,
            "gmail": {
                "adresse": adresse,
                "adresse_provenance": provenance_adresse,
                "mot_de_passe": mdp,
                "serveur": self.connecteurs.serveur_imap(),
                "imposee": self.connecteurs.boite_imposee().map(|b| b.description()),
            },
            "plafonds": plafonds,
            "configure": {
                "brightdata": cle.present,
                "recherche_web": cle.present && !self.zone().await?.is_empty(),
                "gmail": adresse.is_some() && mdp.present,
            },
        }))
    }

    /// Enregistre la clé Bright Data (format vérifié, chiffrée).
    pub async fn enregistrer_brightdata(&self, cle: &str, acteur: &Acteur) -> Resultat<Value> {
        let cle = Secret::new(cle);
        format_cle_brightdata(&cle).map_err(ErreurService::Refus)?;
        self.coffre.ecrire(CLE_BRIGHTDATA, &cle).await?;
        self.noter(acteur, "enregistré {ta} clé Bright Data (chiffrée)")
            .await?;
        self.etat().await
    }

    /// Supprime la clé Bright Data enregistrée.
    pub async fn supprimer_brightdata(&self, acteur: &Acteur) -> Resultat<Value> {
        self.coffre.effacer(CLE_BRIGHTDATA).await?;
        self.noter(acteur, "supprimé {ta} clé Bright Data").await?;
        self.etat().await
    }

    /// Teste la clé saisie (ou, à défaut, celle enregistrée) : format, puis appel gratuit.
    pub async fn tester_brightdata(&self, saisie: Option<&str>) -> Resultat<Verification> {
        let cle = match saisie.map(str::trim).filter(|s| !s.is_empty()) {
            Some(s) => Secret::new(s),
            None => match self
                .secret(CLE_BRIGHTDATA, self.secours.brightdata_cle.as_ref())
                .await?
                .0
            {
                Some(s) => s,
                None => return Err(ErreurService::Refus("aucune clé à tester : saisis-en une".into())),
            },
        };
        if let Err(m) = format_cle_brightdata(&cle) {
            return Ok(Verification {
                reussie: false,
                portee: "format seulement (aucun appel)".into(),
                message: m,
            });
        }
        let v = self
            .connecteurs
            .tester_brightdata(&cle, &self.zone().await?)
            .await;
        tracing::info!(reussie = v.reussie, portee = %v.portee, "test de connexion Bright Data : {}", v.message);
        Ok(v)
    }

    /// Enregistre l'adresse et/ou le mot de passe Gmail (un champ vide conserve la valeur existante).
    pub async fn enregistrer_gmail(
        &self,
        adresse: Option<&str>,
        mot_de_passe: Option<&str>,
        acteur: &Acteur,
    ) -> Resultat<Value> {
        let adresse = match adresse.map(str::trim).filter(|a| !a.is_empty()) {
            Some(a) => {
                let a = format_adresse(a).map_err(ErreurService::Refus)?;
                self.depot.ecrire_valeur(ADRESSE_GMAIL, &json!(a)).await?;
                Some(a)
            }
            None => self.adresse_gmail().await?.0,
        };
        if let Some(m) = mot_de_passe.filter(|m| !m.trim().is_empty()) {
            let adresse = adresse
                .as_deref()
                .ok_or_else(|| ErreurService::Refus("indique d'abord l'adresse Gmail".into()))?;
            let secret = mot_de_passe_application(adresse, m).map_err(ErreurService::Refus)?;
            self.coffre.ecrire(CLE_GMAIL, &secret).await?;
        }
        self.noter(acteur, "enregistré {ton} compte Gmail (mot de passe chiffré)")
            .await?;
        self.etat().await
    }

    /// Supprime l'adresse et le mot de passe Gmail enregistrés.
    pub async fn supprimer_gmail(&self, acteur: &Acteur) -> Resultat<Value> {
        self.coffre.effacer(CLE_GMAIL).await?;
        self.depot.effacer_valeur(ADRESSE_GMAIL).await?;
        self.noter(acteur, "supprimé {ton} compte Gmail").await?;
        self.etat().await
    }

    /// Teste Gmail : LOGIN puis LOGOUT, rien n'est déposé. Valeurs saisies ou enregistrées.
    pub async fn tester_gmail(
        &self,
        adresse: Option<&str>,
        mot_de_passe: Option<&str>,
    ) -> Resultat<Verification> {
        let adresse = match adresse.map(str::trim).filter(|a| !a.is_empty()) {
            Some(a) => format_adresse(a).map_err(ErreurService::Refus)?,
            None => self
                .adresse_gmail()
                .await?
                .0
                .ok_or_else(|| ErreurService::Refus("indique l'adresse Gmail".into()))?,
        };
        let mdp = match mot_de_passe.filter(|m| !m.trim().is_empty()) {
            Some(m) => mot_de_passe_application(&adresse, m).map_err(ErreurService::Refus)?,
            None => self
                .secret(CLE_GMAIL, self.secours.gmail_mot_de_passe.as_ref())
                .await?
                .0
                .ok_or_else(|| ErreurService::Refus("aucun mot de passe d'application à tester".into()))?,
        };
        let v = self.connecteurs.tester_gmail(&adresse, &mdp).await;
        tracing::info!(reussie = v.reussie, "test de connexion Gmail : {}", v.message);
        Ok(v)
    }

    /// Clé Bright Data effective (réglages, sinon environnement).
    pub(crate) async fn cle_brightdata(&self) -> Resultat<Option<Secret>> {
        Ok(self
            .secret(CLE_BRIGHTDATA, self.secours.brightdata_cle.as_ref())
            .await?
            .0)
    }

    /// Fabrique des adaptateurs.
    pub(crate) fn connecteurs(&self) -> &Arc<dyn Connecteurs> {
        &self.connecteurs
    }

    /// Source de démonstration.
    #[must_use]
    pub fn source_demo(&self) -> Arc<dyn SourceOffres> {
        self.connecteurs.demo()
    }

    /// Boîte active : imposée (démo), sinon Gmail configuré, sinon aucune.
    pub async fn boite(&self) -> Resultat<Option<Arc<dyn Boite>>> {
        if let Some(b) = self.connecteurs.boite_imposee() {
            return Ok(Some(b));
        }
        let (adresse, _) = self.adresse_gmail().await?;
        let (mdp, _) = self
            .secret(CLE_GMAIL, self.secours.gmail_mot_de_passe.as_ref())
            .await?;
        Ok(match (adresse, mdp) {
            (Some(a), Some(m)) => Some(self.connecteurs.gmail(&a, m)),
            _ => None,
        })
    }
}
