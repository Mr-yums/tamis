//! Assemblage minimal en mémoire (tests et démonstrations) : base SQLite en mémoire, coffre chiffré
//! avec une clé aléatoire jetable, connecteurs fournis par l'appelant.

use std::path::PathBuf;
use std::sync::Arc;

use ring::rand::{SecureRandom, SystemRandom};
use tamis_services::ports::{Boite, ErreurDepot};
use tamis_services::reglages::Secours;
use tamis_services::Application;

use crate::boites::BoiteMemoire;
use crate::coffre::CoffreChiffre;
use crate::connecteurs::{ConnecteursReels, ServeurImap};
use crate::sources::scraper::API;
use crate::stockage::SqliteDepot;

impl ConnecteursReels {
    /// Connecteurs de démonstration : snapshot rejoué, boîte de démonstration imposée.
    #[must_use]
    pub fn demonstration(snapshot: PathBuf) -> Self {
        Self {
            snapshot_demo: snapshot,
            api_brightdata: API.into(),
            google: crate::sources::redirection::GOOGLE.into(),
            imap: ServeurImap::default(),
            boite_imposee: Some(Arc::new(BoiteMemoire::default()) as Arc<dyn Boite>),
        }
    }
}

/// Application complète en mémoire. Renvoie aussi le stockage (pour inspecter les octets en test).
pub fn application_en_memoire(
    connecteurs: ConnecteursReels,
    secours: Secours,
    tarif_pour_mille_usd: f64,
) -> Result<(Application, SqliteDepot), ErreurDepot> {
    let depot = SqliteDepot::en_memoire()?;
    let mut cle = [0u8; 32];
    SystemRandom::new()
        .fill(&mut cle)
        .map_err(|_| ErreurDepot("générateur aléatoire indisponible".into()))?;
    let coffre = CoffreChiffre::new(depot.clone(), &cle)?;
    let app = Application::new(
        Arc::new(depot.clone()),
        Arc::new(coffre),
        Arc::new(connecteurs),
        secours,
        tarif_pour_mille_usd,
    );
    Ok((app, depot))
}
