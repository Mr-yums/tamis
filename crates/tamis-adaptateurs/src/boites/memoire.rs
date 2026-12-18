//! Boîte de démonstration en mémoire : garde les brouillons dans le
//! processus. Toujours présentée comme « démonstration », jamais comme Gmail.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use tamis_services::ports::{Boite, DepotEffectue, ErreurBoite, MessageBrouillon};

use super::mime::composer;

/// Dossier simulé.
pub const DOSSIER_DEMO: &str = "Brouillons (démonstration)";

/// Boîte en mémoire.
#[derive(Debug, Clone, Default)]
pub struct BoiteMemoire {
    deposes: Arc<Mutex<Vec<String>>>,
}

impl BoiteMemoire {
    /// Messages MIME déposés.
    #[must_use]
    pub fn deposes(&self) -> Vec<String> {
        self.deposes.lock().map(|v| v.clone()).unwrap_or_default()
    }
}

#[async_trait]
impl Boite for BoiteMemoire {
    fn description(&self) -> String {
        "Boîte de démonstration (pas Gmail)".into()
    }

    fn reelle(&self) -> bool {
        false
    }

    async fn deposer_brouillon(&self, message: &MessageBrouillon) -> Result<DepotEffectue, ErreurBoite> {
        let mime = composer(message, "demo@example.com", &chrono::Local::now().to_rfc2822());
        self.deposes
            .lock()
            .map_err(|_| ErreurBoite("boîte de démonstration indisponible".into()))?
            .push(mime);
        Ok(DepotEffectue {
            dossier: DOSSIER_DEMO.into(),
        })
    }
}
