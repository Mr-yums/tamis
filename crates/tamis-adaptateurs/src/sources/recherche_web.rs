//! Recherche web d'offres avec l'OFFRE GRATUITE de Bright Data (zone Web Unlocker du client) :
//! 1. recherche Google simple (`POST /request`, `brd_json=1`, `parsed_light` : la forme exacte du
//!    serveur MCP officiel) ; redirections Google opaques déballées sans crédit ;
//! 2. tri des résultats : annonces individuelles gardées ; listes d'un site lisible mises de côté ;
//!    le reste compté à part, jamais comme offre ;
//! 3. si les annonces manquent : lecture d'une page de liste en Markdown (celle de Google, sinon la
//!    recherche Indeed) et extraction de ses liens d'annonces ;
//! 4. lecture de chaque annonce en Markdown ; annonce close signalée et non rangée.
//!
//! Constaté en vrai (14/12/2026) : une requête avec plusieurs `site:` reliés par OR rend
//! `organic: []` ; la page 2 (`start=10`) rend un corps vide + `x-brd-error`.
//! Chaque requête consomme un crédit du pool mensuel : il est RÉSERVÉ avant l'appel (plafond local)
//! et RENDU si Bright Data n'a rien facturé (erreur, réponse vide).

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::json;
use sha2::{Digest, Sha256};
use tamis_domaine::annonce::{annonce_close, nature, texte_parle_de, Nature};
use tamis_domaine::page::{en_tete, nettoyer_page};
use tamis_domaine::lien::page_publique;
use tamis_domaine::requete::requete;
use tamis_domaine::{OffreBrute, Recherche};
use tamis_services::ports::{BudgetCredits, ErreurSource, LotCollecte, SourceOffres};

use super::diagnostic::{entetes_erreur, journaliser};
use super::listes::{annonces_de_la_liste, liste_indeed, liste_lisible};
use super::redirection::{Deballeur, GOOGLE};
use super::serp::{lire_resultats, Resultat};
use crate::secret::Secret;
use crate::sources::refus::RefusCle;

/// Texte d'annonce gardé au plus (caractères) : au-delà, menus et pieds de page.
const TEXTE_MAX: usize = 30_000;
/// Début du message d'une réponse vide de Bright Data (rien livré, non facturé).
const VIDE: &str = "Bright Data n'a rien livré";
/// Annonces visées par page de liste lue.
const PAR_LISTE: u32 = 10;
/// Pages de liste lues au plus par collecte.
const LISTES_MAX: u32 = 3;

/// Pages de liste lues au plus pour viser `nombre` annonces.
#[must_use]
pub fn listes_a_lire(nombre: u32) -> u32 {
    nombre.div_ceil(PAR_LISTE).clamp(1, LISTES_MAX)
}

/// Erreur qui arrête toute la collecte (plafond, compteur, clé refusée) ; les autres sont signalées.
fn fatale(e: &ErreurSource) -> bool {
    e.0.contains("plafond") || e.0.contains("compteur de crédits") || e.0.contains(": Clé ")
}

/// Source « recherche web » (offre gratuite).
pub struct RechercheWeb {
    cle: Secret,
    zone: String,
    api: String,
    budget: Arc<dyn BudgetCredits>,
    client: reqwest::Client,
    delai: Duration,
    deballeur: Deballeur,
}

impl RechercheWeb {
    /// Crée la source. `api` permet de viser un serveur simulé.
    #[must_use]
    pub fn new(cle: Secret, zone: &str, api: &str, budget: Arc<dyn BudgetCredits>) -> Self {
        Self {
            cle,
            zone: zone.to_string(),
            api: api.trim_end_matches('/').to_string(),
            budget,
            client: reqwest::Client::new(),
            delai: Duration::from_secs(60),
            deballeur: Deballeur::new(GOOGLE),
        }
    }

    /// Base des redirections Google (serveur simulé en test).
    #[must_use]
    pub fn avec_google(mut self, google: &str) -> Self {
        self.deballeur = Deballeur::new(google);
        self
    }

    /// Règle le délai d'une requête (tests).
    #[must_use]
    pub fn avec_delai(mut self, delai: Duration) -> Self {
        self.delai = delai;
        self
    }

    /// Une requête `POST /request` (un crédit, réservé avant l'appel). Le crédit est RENDU quand
    /// Bright Data n'a pas facturé : requête jamais partie, clé refusée, réponse en erreur (seules les
    /// requêtes réussies sont facturées). Un délai dépassé reste compté (facturation inconnue).
    async fn requete(&self, url: &str, format: &str, etape: &str) -> Result<String, ErreurSource> {
        self.budget.reserver(1).await.map_err(ErreurSource)?;
        let corps = json!({"zone": self.zone, "url": url, "format": "raw", "data_format": format});
        let envoi = self
            .client
            .post(format!("{}/request", self.api))
            .bearer_auth(self.cle.exposer())
            .timeout(self.delai)
            .json(&corps)
            .send()
            .await;
        let reponse = match envoi {
            Ok(r) => r,
            Err(e) if e.is_timeout() => {
                return Err(ErreurSource(format!("{etape} : Bright Data n'a pas répondu à temps")))
            }
            Err(e) => {
                self.rendre().await?;
                return Err(ErreurSource(format!("{etape} : réseau ({})", e.without_url())));
            }
        };
        let statut = reponse.status();
        let erreurs = entetes_erreur(reponse.headers());
        let texte = match reponse.text().await {
            Ok(t) => t,
            Err(_) => return Err(ErreurSource(format!("{etape} : réponse interrompue"))),
        };
        journaliser(etape, statut.as_u16(), &erreurs, &texte, &self.cle);
        if statut.is_success() && !(texte.trim().is_empty() && !erreurs.is_empty()) {
            return Ok(texte);
        }
        self.rendre().await?;
        if let Some(refus) = RefusCle::classer(statut.as_u16(), &texte, &self.cle) {
            return Err(ErreurSource(format!("{etape} : {}", refus.message())));
        }
        if statut.is_client_error() {
            return Err(ErreurSource(format!(
                "{etape} : requête refusée par Bright Data ({statut}) ; vérifie que la zone « {} » \
                 existe et est une zone Web Unlocker active",
                self.zone
            )));
        }
        if statut.is_success() {
            // Réponse 200 vide + en-tête d'erreur (ex. « redirect location was rejected ») : rien
            // n'a été livré, Bright Data ne la facture pas.
            return Err(ErreurSource(format!(
                "{etape} : {VIDE} ({}), crédit rendu",
                erreurs.trim_start_matches("x-brd-error=")
            )));
        }
        Err(ErreurSource(format!("{etape} : réponse {statut} de Bright Data (non facturée)")))
    }

    /// Rend le crédit d'une requête que Bright Data n'a pas facturée.
    async fn rendre(&self) -> Result<(), ErreurSource> {
        self.budget.corriger(1, 0).await.map_err(ErreurSource)
    }

    /// La page de résultats Google (une seule : la page 2, `start=10`, est souvent refusée par
    /// Bright Data, « redirect location was rejected »), redirections déballées ; rend aussi les liens
    /// non déballés. Même forme de requête que le serveur MCP officiel (`search_engine`).
    async fn rechercher(&self, recherche: &Recherche) -> Result<(Vec<Resultat>, u64), ErreurSource> {
        let mut url = url::Url::parse("https://www.google.com/search")
            .map_err(|_| ErreurSource("adresse de recherche invalide".into()))?;
        url.query_pairs_mut()
            .append_pair("q", &requete(recherche))
            .append_pair("start", "0")
            .append_pair("gl", &recherche.pays.to_ascii_lowercase())
            .append_pair("brd_json", "1");
        let corps = self.requete(url.as_str(), "parsed_light", "recherche").await?;
        let resultats = lire_resultats(&corps).map_err(|e| ErreurSource(format!("recherche : {e}")))?;
        let (resultats, perdus) = self.deballeur.deballer(resultats).await;
        if perdus > 0 {
            tracing::info!(perdus, "liens Google non déballés, écartés");
        }
        Ok((resultats, perdus))
    }

    /// Lit une annonce ; un échec de lecture donne une offre SANS texte (refusée visiblement).
    async fn lire(
        &self,
        r: &Resultat,
        mots_cles: &str,
        lot: &mut LotCollecte,
    ) -> Result<Option<OffreBrute>, ErreurSource> {
        let texte = match self.requete(&r.lien, "markdown", "lecture").await {
            Ok(t) => t.trim().chars().take(TEXTE_MAX).collect::<String>(),
            Err(e) if fatale(&e) => return Err(e),
            Err(e) => {
                lot.illisibles.push(format!("« {} » non lue : {}", r.titre, e.0));
                String::new()
            }
        };
        lot.enregistrements += 1;
        if annonce_close(&texte).is_some() {
            lot.closes += 1;
            return Ok(None);
        }
        let texte = if texte.is_empty() || texte_parle_de(&texte, mots_cles) {
            // Sans les menus du site ni la liste de ses autres offres (contrats, télétravail et
            // exigences ne doivent venir que de l'annonce).
            nettoyer_page(&texte)
        } else {
            lot.illisibles.push(format!(
                "« {} » : page lue sans le texte de l'annonce (site qui l'affiche par script ?)",
                r.titre
            ));
            String::new()
        };
        // Intitulé, entreprise, lieu : la page d'abord (titre `#`, champs), le titre Google ensuite.
        let entete = en_tete(&texte, &r.titre);
        let empreinte = Sha256::digest(r.lien.as_bytes());
        Ok(Some(OffreBrute {
            id_source: empreinte.iter().take(8).map(|o| format!("{o:02x}")).collect(),
            source: "web".into(),
            titre: entete.titre,
            entreprise: entete.entreprise,
            lieu: entete.lieu,
            texte,
            url: r.lien.clone(),
            lien_candidature: None,
            salaire: None,
        }))
    }
}

#[async_trait]
impl SourceOffres for RechercheWeb {
    fn nom(&self) -> String {
        "Bright Data · recherche web (offre gratuite)".into()
    }

    fn payante(&self) -> bool {
        false
    }

    fn filtre_a_la_source(&self) -> bool {
        true
    }

    fn credits_max(&self, nombre: u32) -> Option<u64> {
        Some(1 + u64::from(listes_a_lire(nombre)) + u64::from(nombre))
    }

    async fn collecter(&self, recherche: Option<&Recherche>) -> Result<LotCollecte, ErreurSource> {
        let recherche =
            recherche.ok_or_else(|| ErreurSource("une recherche web demande des mots-clés".into()))?;
        let (utilises_avant, _) = self.budget.etat().await.map_err(ErreurSource)?;
        let mut lot = LotCollecte::default();
        let issue = self.parcourir(recherche, &mut lot).await;
        let (utilises_apres, _) = self.budget.etat().await.map_err(ErreurSource)?;
        lot.credits = utilises_apres.saturating_sub(utilises_avant);
        match issue {
            Ok(()) => Ok(lot),
            // Des crédits sont partis : le rapport doit les compter, l'erreur reste visible.
            Err(e) if lot.credits > 0 => {
                lot.interruption = Some(e.0);
                Ok(lot)
            }
            Err(e) => Err(e),
        }
    }
}

impl RechercheWeb {
    /// Recherche Google, puis pages de liste (celles de Google, sinon la recherche Indeed), puis
    /// lecture des annonces, dans `lot`.
    async fn parcourir(&self, recherche: &Recherche, lot: &mut LotCollecte) -> Result<(), ErreurSource> {
        let voulues = recherche.nombre as usize;
        let mut vus = HashSet::new();
        let mut annonces = Vec::new();
        let mut listes = Vec::new();
        match self.rechercher(recherche).await {
            Ok((resultats, perdus)) => {
                lot.hors_annonces += perdus;
                for r in resultats.into_iter().filter(|r| vus.insert(r.lien.clone())) {
                    if nature(&r.lien, &r.titre) == Nature::Annonce && page_publique(&r.lien) {
                        annonces.push(r);
                    } else if liste_lisible(&r.lien, &r.titre) {
                        listes.push(r.lien);
                    } else {
                        lot.hors_annonces += 1;
                    }
                }
            }
            Err(e) if fatale(&e) => return Err(e),
            Err(e) => lot.illisibles.push(format!("{e} ; repli sur la recherche Indeed")),
        }
        if listes.is_empty() {
            listes.push(liste_indeed(recherche));
        }
        for liste in listes.iter().take(listes_a_lire(recherche.nombre) as usize) {
            if annonces.len() >= voulues {
                break;
            }
            match self.requete(liste, "markdown", "liste").await {
                Ok(md) => annonces.extend(
                    annonces_de_la_liste(&md, liste)
                        .into_iter()
                        .filter(|r| vus.insert(r.lien.clone())),
                ),
                Err(e) if fatale(&e) && !annonces.is_empty() => break,
                Err(e) if fatale(&e) => return Err(e),
                Err(e) => lot.illisibles.push(format!("liste {liste} non lue : {e}")),
            }
        }
        annonces.truncate(voulues);
        for r in &annonces {
            match self.lire(r, &recherche.mots_cles, lot).await {
                Ok(Some(offre)) => lot.offres.push(offre),
                Ok(None) => {}
                Err(e) if e.0.contains("plafond") && !lot.offres.is_empty() => {
                    lot.illisibles.push(format!("lecture arrêtée : {}", e.0));
                    break;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::listes_a_lire;

    #[test]
    fn listes_bornees() {
        assert_eq!(listes_a_lire(1), 1);
        assert_eq!(listes_a_lire(10), 1);
        assert_eq!(listes_a_lire(25), 3);
        assert_eq!(listes_a_lire(500), 3);
    }
}
