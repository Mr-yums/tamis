//! Connecteurs réels : fabrique les sources et boîtes à partir des réglages du moment, et exécute
//! les tests de connexion gratuits (zones actives Bright Data ; LOGIN/LOGOUT IMAP).

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use tamis_services::ports::{
    Boite, BudgetCredits, Connecteurs, ReleveBrightData, SourceOffres, Verification,
};
use tamis_services::secret::Secret;
use tamis_services::sources::JeuBrightData;

use crate::boites::{BoiteImap, ConfigImap};
use crate::sources::compte::verifier_cle;
use crate::sources::jeux::{Glassdoor, Indeed, JeuDonnees, Linkedin};
use crate::sources::{RechercheWeb, RejeuFichier, ScraperBrightData};

/// Serveur IMAP (réglage technique : Gmail par défaut, faux serveur local en recette).
#[derive(Debug, Clone)]
pub struct ServeurImap {
    /// Hôte.
    pub hote: String,
    /// Port.
    pub port: u16,
    /// TLS (obligatoire hors de la machine locale).
    pub chiffrement: bool,
}

impl Default for ServeurImap {
    fn default() -> Self {
        Self {
            hote: "imap.gmail.com".into(),
            port: 993,
            chiffrement: true,
        }
    }
}

/// Connecteurs de production.
#[derive(Clone)]
pub struct ConnecteursReels {
    /// Snapshot de démonstration.
    pub snapshot_demo: PathBuf,
    /// Adresse de l'API Bright Data (modifiable pour un serveur simulé).
    pub api_brightdata: String,
    /// Base des redirections Google déballées par la recherche web (serveur simulé en test).
    pub google: String,
    /// Serveur IMAP.
    pub imap: ServeurImap,
    /// Boîte imposée (démonstration).
    pub boite_imposee: Option<Arc<dyn Boite>>,
}

impl ConnecteursReels {
    fn config(&self, adresse: &str, mot_de_passe: Secret) -> ConfigImap {
        ConfigImap {
            serveur: self.imap.hote.clone(),
            port: self.imap.port,
            adresse: adresse.to_string(),
            mot_de_passe,
            chiffrement: self.imap.chiffrement,
        }
    }
}

#[async_trait]
impl Connecteurs for ConnecteursReels {
    fn demo(&self) -> Arc<dyn SourceOffres> {
        Arc::new(RejeuFichier::new(self.snapshot_demo.clone()))
    }

    fn jeu(
        &self,
        cle: Secret,
        jeu: JeuBrightData,
        id_jeu: &str,
        budget: Arc<dyn BudgetCredits>,
    ) -> Arc<dyn SourceOffres> {
        let adaptateur: Arc<dyn JeuDonnees> = match jeu {
            JeuBrightData::Linkedin => Arc::new(Linkedin),
            JeuBrightData::Indeed => Arc::new(Indeed),
            JeuBrightData::Glassdoor => Arc::new(Glassdoor),
        };
        Arc::new(ScraperBrightData::new(cle, &self.api_brightdata, adaptateur, id_jeu).avec_budget(budget))
    }

    async fn consommation(&self, cle: &Secret, zone: &str, du: &str, au: &str) -> ReleveBrightData {
        crate::sources::consommation::releve(cle, &self.api_brightdata, zone, du, au).await
    }

    fn recherche_web(
        &self,
        cle: Secret,
        zone: &str,
        budget: Arc<dyn BudgetCredits>,
    ) -> Arc<dyn SourceOffres> {
        Arc::new(RechercheWeb::new(cle, zone, &self.api_brightdata, budget).avec_google(&self.google))
    }

    fn gmail(&self, adresse: &str, mot_de_passe: Secret) -> Arc<dyn Boite> {
        Arc::new(BoiteImap::new(self.config(adresse, mot_de_passe)))
    }

    fn boite_imposee(&self) -> Option<Arc<dyn Boite>> {
        self.boite_imposee.clone()
    }

    fn serveur_imap(&self) -> String {
        let chiffre = if self.imap.chiffrement {
            "TLS"
        } else {
            "sans chiffrement, local"
        };
        format!("{}:{} ({chiffre})", self.imap.hote, self.imap.port)
    }

    async fn tester_brightdata(&self, cle: &Secret, zone: &str) -> Verification {
        verifier_cle(cle, &self.api_brightdata, zone).await
    }

    async fn tester_gmail(&self, adresse: &str, mot_de_passe: &Secret) -> Verification {
        let boite = BoiteImap::new(self.config(adresse, mot_de_passe.clone()));
        let portee = "LOGIN puis LOGOUT IMAP, rien n'est déposé".to_string();
        match boite.verifier().await {
            Ok(()) => Verification {
                reussie: true,
                portee,
                message: format!("Connexion réussie à {}.", self.serveur_imap()),
            },
            Err(e) => Verification {
                reussie: false,
                portee,
                message: format!("Échec : {e}."),
            },
        }
    }
}
