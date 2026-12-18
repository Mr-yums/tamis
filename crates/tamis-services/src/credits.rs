//! Crédits gratuits du mois : compteur persistant, une valeur par mois (« credits.AAAA-MM ») et une par
//! source (« credits.AAAA-MM.web », « ….linkedin »…), réservé AVANT chaque requête. Le pool Bright Data
//! est partagé avec tes autres usages : ce compteur ne voit que Tamis ; la lecture réelle du compte est
//! dans `consommation`.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::collecte::ChoixSource;
use crate::ports::{BudgetCredits, Depot};
use crate::verrou::Verrou;

/// Crédits publiés de l'offre gratuite, par mois et par compte (pool partagé).
pub const OFFRE_GRATUITE_PAR_MOIS: u64 = 5000;

/// Mois courant, « AAAA-MM ».
#[must_use]
pub fn mois_courant() -> String {
    chrono::Local::now().format("%Y-%m").to_string()
}

fn cle_du_mois() -> String {
    format!("credits.{}", mois_courant())
}

/// Compteur mensuel des crédits consommés par Tamis, attribués à une source.
#[derive(Clone)]
pub struct CreditsMensuels {
    depot: Arc<dyn Depot>,
    plafond: u64,
    source: Option<ChoixSource>,
    ecriture: Verrou,
}

impl CreditsMensuels {
    /// Compteur borné par `plafond` crédits ce mois-ci.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>, plafond: u64) -> Self {
        Self {
            depot,
            plafond,
            source: None,
            ecriture: Verrou::default(),
        }
    }

    /// Même compteur, qui attribue aussi chaque crédit à `source`.
    #[must_use]
    pub fn pour(mut self, source: ChoixSource) -> Self {
        self.source = Some(source);
        self
    }

    async fn lire(&self, cle: &str) -> Result<u64, String> {
        match self.depot.valeur(cle).await {
            Ok(None) => Ok(0),
            Ok(Some(v)) => v
                .as_u64()
                .ok_or_else(|| "compteur de crédits illisible : collecte refusée par prudence".into()),
            Err(_) => Err("compteur de crédits indisponible : collecte refusée par prudence".into()),
        }
    }

    async fn ecrire(&self, cle: &str, valeur: u64) -> Result<(), String> {
        self.depot
            .ecrire_valeur(cle, &json!(valeur))
            .await
            .map_err(|_| "compteur de crédits non enregistré : requête annulée".to_string())
    }

    /// Ajoute `plus` puis retire `moins` au total et à la source (jamais sous zéro).
    async fn bouger(&self, plus: u64, moins: u64) -> Result<(), String> {
        let total = cle_du_mois();
        let t = self.lire(&total).await?;
        self.ecrire(&total, (t + plus).saturating_sub(moins)).await?;
        if let Some(s) = self.source {
            let cle = format!("{total}.{}", s.code());
            let n = self.lire(&cle).await?;
            self.ecrire(&cle, (n + plus).saturating_sub(moins)).await?;
        }
        Ok(())
    }

    /// Crédits du mois par source (code → crédits), sources jamais utilisées comprises (0).
    pub async fn par_source(&self) -> Result<BTreeMap<String, u64>, String> {
        let mut v = BTreeMap::new();
        for s in ChoixSource::REELLES {
            v.insert(
                s.code().to_string(),
                self.lire(&format!("{}.{}", cle_du_mois(), s.code())).await?,
            );
        }
        Ok(v)
    }
}

#[async_trait]
impl BudgetCredits for CreditsMensuels {
    async fn reserver(&self, n: u64) -> Result<(), String> {
        // Une réservation à la fois (lecture puis écriture du compteur).
        let _jeton = self
            .ecriture
            .prendre()
            .ok_or_else(|| "compteur de crédits occupé : réessaie".to_string())?;
        let utilises = self.lire(&cle_du_mois()).await?;
        if utilises + n > self.plafond {
            return Err(format!(
                "plafond de crédits du mois atteint ({utilises} utilisés sur {} autorisés à Tamis) : \
                 relève-le dans Réglages › Collecte ou attends le 1er du mois",
                self.plafond
            ));
        }
        self.bouger(n, 0).await
    }

    async fn corriger(&self, reserves: u64, consommes: u64) -> Result<(), String> {
        let _jeton = self
            .ecriture
            .prendre()
            .ok_or_else(|| "compteur de crédits occupé : réessaie".to_string())?;
        if consommes >= reserves {
            self.bouger(consommes - reserves, 0).await
        } else {
            self.bouger(0, reserves - consommes).await
        }
    }

    async fn etat(&self) -> Result<(u64, u64), String> {
        Ok((self.lire(&cle_du_mois()).await?, self.plafond))
    }
}

/// Valeur JSON de l'état des crédits (pour l'écran Réglages).
#[must_use]
pub fn etat_json(utilises: u64, plafond: u64, par_source: &BTreeMap<String, u64>) -> Value {
    json!({
        "utilises_ce_mois": utilises,
        "plafond_mensuel": plafond,
        "offre_gratuite_par_mois": OFFRE_GRATUITE_PAR_MOIS,
        "mois": mois_courant(),
        "par_source": par_source,
    })
}
