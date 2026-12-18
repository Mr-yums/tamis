//! Jeux de données Bright Data (API « datasets v3 », doc :
//! `https://docs.brightdata.com/products/scrapers/scrapers-library/async-requests`) : déclenchement d'une
//! collecte par mots-clés (`POST /datasets/v3/trigger`), suivi (`/progress`), téléchargement
//! (`/snapshot`). Le même parcours sert LinkedIn Jobs, Indeed et Glassdoor : seul le jeu change.
//!
//! Coût publié : 1 crédit par enregistrement livré, sur le pool gratuit du mois. Tamis RÉSERVE le
//! nombre d'offres visé (`limit_per_input`) avant le déclenchement, puis rend ce qui n'a pas été livré.
//! La clé du client vient de l'écran Réglages (chiffrée), jamais écrite dans le code ni journalisée.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use tamis_domaine::Recherche as Criteres;
use tamis_services::ports::{BudgetCredits, ErreurSource, LotCollecte, SourceOffres};

use super::jeux::{lot_depuis_snapshot, Glassdoor, JeuDonnees};
use crate::secret::Secret;
use crate::sources::refus::RefusCle;

/// Identifiant du jeu de données « Glassdoor job listings » chez Bright Data.
pub const DATASET_GLASSDOOR: &str = "gd_lpfbbndm1xnopbrcr0";
/// Adresse de l'API.
pub const API: &str = "https://api.brightdata.com";

/// Source « jeu de données Bright Data ».
#[derive(Clone)]
pub struct ScraperBrightData {
    jeu: Arc<dyn JeuDonnees>,
    id_jeu: String,
    budget: Option<Arc<dyn BudgetCredits>>,
    cle: Secret,
    api: String,
    attente_max: Duration,
    intervalle: Duration,
    delai: Duration,
    client: reqwest::Client,
}

/// Délai d'une requête JSON (déclenchement, suivi) : au-delà, la requête est abandonnée.
const DELAI_REQUETE: Duration = Duration::from_secs(60);
/// Délai du téléchargement du snapshot (plus gros).
const DELAI_TELECHARGEMENT: Duration = Duration::from_secs(300);

/// Ajoute à une erreur survenue APRÈS le déclenchement que la collecte existe chez Bright Data.
fn deja_lancee(snapshot: &str) -> impl Fn(ErreurSource) -> ErreurSource + '_ {
    move |e| {
        ErreurSource(format!(
            "{} — la collecte {snapshot} a bien été lancée chez Bright Data : elle peut être facturée et \
             ses résultats restent consultables dans ton tableau de bord Bright Data",
            e.0
        ))
    }
}

impl ScraperBrightData {
    /// Crée la source pour `jeu` (identifiant `id_jeu`). `api` permet de viser un serveur de test.
    #[must_use]
    pub fn new(cle: Secret, api: &str, jeu: Arc<dyn JeuDonnees>, id_jeu: &str) -> Self {
        Self {
            jeu,
            id_jeu: id_jeu.to_string(),
            budget: None,
            cle,
            api: api.trim_end_matches('/').to_string(),
            attente_max: Duration::from_secs(20 * 60),
            intervalle: Duration::from_secs(15),
            delai: DELAI_REQUETE,
            client: reqwest::Client::new(),
        }
    }

    /// Source Glassdoor avec l'identifiant du catalogue (tests, compatibilité).
    #[must_use]
    pub fn glassdoor(cle: Secret, api: &str) -> Self {
        Self::new(cle, api, Arc::new(Glassdoor), DATASET_GLASSDOOR)
    }

    /// Compte les crédits sur ce budget (réservés avant le déclenchement).
    #[must_use]
    pub fn avec_budget(mut self, budget: Arc<dyn BudgetCredits>) -> Self {
        self.budget = Some(budget);
        self
    }

    /// Règle l'attente (tests).
    #[must_use]
    pub fn avec_attente(mut self, max: Duration, intervalle: Duration) -> Self {
        self.attente_max = max;
        self.intervalle = intervalle;
        self
    }

    /// Règle le délai d'une requête (tests).
    #[must_use]
    pub fn avec_delai(mut self, delai: Duration) -> Self {
        self.delai = delai;
        self
    }

    async fn json(&self, requete: reqwest::RequestBuilder, etape: &str) -> Result<Value, ErreurSource> {
        let reponse = requete
            .bearer_auth(self.cle.exposer())
            .timeout(self.delai)
            .send()
            .await
            .map_err(|e| erreur_reseau(etape, e))?;
        let reponse = RefusCle::depuis(reponse, &self.cle)
            .await
            .map_err(|r| ErreurSource(format!("{etape} : {}", r.message())))?;
        let statut = reponse.status();
        if !statut.is_success() {
            return Err(ErreurSource(format!("{etape} : réponse {statut}")));
        }
        reponse
            .json()
            .await
            .map_err(|_| ErreurSource(format!("{etape} : réponse illisible")))
    }

    async fn declencher(&self, criteres: &Criteres) -> Result<String, ErreurSource> {
        let url = format!(
            "{}/datasets/v3/trigger?dataset_id={}&include_errors=true&type=discover_new&discover_by=keyword",
            self.api, self.id_jeu
        );
        let corps = json!({"input": [self.jeu.entree(criteres)], "limit_per_input": criteres.nombre});
        let v = self
            .json(self.client.post(url).json(&corps), "déclenchement")
            .await?;
        v.get("snapshot_id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| {
                ErreurSource("déclenchement : Bright Data n'a renvoyé aucun identifiant de collecte".into())
            })
    }

    async fn attendre(&self, snapshot: &str) -> Result<(), ErreurSource> {
        let debut = tokio::time::Instant::now();
        loop {
            let url = format!("{}/datasets/v3/progress/{snapshot}", self.api);
            let v = self.json(self.client.get(url), "suivi").await?;
            match v.get("status").and_then(Value::as_str) {
                Some("ready") => return Ok(()),
                Some("failed" | "canceled") => {
                    return Err(ErreurSource(
                        "collecte en échec ou annulée chez Bright Data".into(),
                    ))
                }
                _ if debut.elapsed() > self.attente_max => {
                    return Err(ErreurSource(
                        "collecte trop longue : les résultats de Bright Data ne sont pas encore prêts".into(),
                    ))
                }
                _ => tokio::time::sleep(self.intervalle).await,
            }
        }
    }
}

impl ScraperBrightData {
    async fn telecharger(&self, snapshot: &str) -> Result<String, ErreurSource> {
        let url = format!("{}/datasets/v3/snapshot/{snapshot}?format=json", self.api);
        let reponse = self
            .client
            .get(url)
            .bearer_auth(self.cle.exposer())
            .timeout(DELAI_TELECHARGEMENT.max(self.delai))
            .send()
            .await
            .map_err(|e| erreur_reseau("téléchargement", e))?;
        // 202 = snapshot encore en construction : ce n'est pas un résultat.
        if reponse.status() == reqwest::StatusCode::ACCEPTED {
            return Err(ErreurSource("téléchargement : résultats pas encore prêts".into()));
        }
        reponse
            .error_for_status()
            .map_err(|e| ErreurSource(format!("téléchargement : {}", e.without_url())))?
            .text()
            .await
            .map_err(|_| ErreurSource("téléchargement interrompu".into()))
    }
}

/// Message d'une erreur réseau, sans l'URL (qui pourrait contenir des paramètres).
fn erreur_reseau(etape: &str, e: reqwest::Error) -> ErreurSource {
    if e.is_timeout() {
        ErreurSource(format!("{etape} : Bright Data n'a pas répondu à temps"))
    } else {
        ErreurSource(format!("{etape} : réseau ({})", e.without_url()))
    }
}

impl ScraperBrightData {
    async fn rendre(&self, reserves: u64, consommes: u64) -> Result<(), ErreurSource> {
        match &self.budget {
            Some(b) => b.corriger(reserves, consommes).await.map_err(ErreurSource),
            None => Ok(()),
        }
    }
}

#[async_trait]
impl SourceOffres for ScraperBrightData {
    fn nom(&self) -> String {
        format!("Bright Data · {}", self.jeu.libelle())
    }

    fn payante(&self) -> bool {
        false
    }

    fn filtre_a_la_source(&self) -> bool {
        true
    }

    fn credits_max(&self, nombre: u32) -> Option<u64> {
        Some(u64::from(nombre))
    }

    async fn collecter(&self, criteres: Option<&Criteres>) -> Result<LotCollecte, ErreurSource> {
        if self.cle.est_vide() {
            return Err(ErreurSource(
                "aucune clé Bright Data : ajoute-la dans Réglages".into(),
            ));
        }
        let criteres =
            criteres.ok_or_else(|| ErreurSource("une collecte Bright Data demande une recherche".into()))?;
        let reserves = u64::from(criteres.nombre);
        if let Some(b) = &self.budget {
            b.reserver(reserves).await.map_err(ErreurSource)?;
        }
        let snapshot = match self.declencher(criteres).await {
            Ok(s) => s,
            Err(e) => {
                // Rien n'a été lancé : les crédits réservés sont rendus.
                self.rendre(reserves, 0).await?;
                return Err(e);
            }
        };
        // Après le déclenchement, une erreur garde la réservation : la collecte peut être facturée.
        self.attendre(&snapshot).await.map_err(deja_lancee(&snapshot))?;
        let contenu = self
            .telecharger(&snapshot)
            .await
            .map_err(deja_lancee(&snapshot))?;
        let mut lot = lot_depuis_snapshot(&contenu, self.jeu.as_ref()).map_err(ErreurSource)?;
        self.rendre(reserves, lot.enregistrements).await?;
        if self.budget.is_some() {
            lot.credits = lot.enregistrements;
        }
        Ok(lot)
    }
}
