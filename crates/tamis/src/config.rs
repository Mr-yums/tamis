//! Configuration par variables d'environnement (conteneur). Le client n'a RIEN à y mettre : clés et
//! compte Gmail se saisissent dans l'écran Réglages (chiffrés dans le volume). Les variables de
//! secrets restent un secours pour les développeurs ; elles se lisent dans une variable ou, mieux,
//! dans un fichier (`…_FICHIER`, ex. secret Docker), et ne sont jamais journalisées.

use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::Context;
use tamis_adaptateurs::connecteurs::ServeurImap;
use tamis_adaptateurs::Secret;
use tamis_services::reglages::Secours;

/// Configuration complète.
#[derive(Debug, Clone)]
pub struct Config {
    /// Adresse d'écoute.
    pub adresse: SocketAddr,
    /// Fichier SQLite.
    pub base: PathBuf,
    /// Fichier de la clé de chiffrement des secrets (créé au premier démarrage, 600).
    pub cle_secrets: PathBuf,
    /// Ancien emplacement de la clé (dans le volume des données), déménagée au démarrage si besoin.
    pub ancienne_cle: PathBuf,
    /// Snapshot de démonstration.
    pub snapshot_demo: PathBuf,
    /// Adresse de l'API Bright Data.
    pub api_brightdata: String,
    /// Serveur IMAP.
    pub imap: ServeurImap,
    /// Boîte de démonstration imposée (aucune vraie messagerie).
    pub boite_demo: bool,
    /// Secours développeur (variables d'environnement).
    pub secours: Secours,
    /// Tarif d'estimation ($ / 1 000 enregistrements).
    pub tarif_pour_mille_usd: f64,
    /// CV à importer au premier démarrage (démo).
    pub cv_initial: Option<PathBuf>,
    /// Lancer une collecte de démonstration au premier démarrage si la base est vide.
    pub collecte_au_demarrage: bool,
    /// Dossier des exports (CV joint par référence de fichier) : `TAMIS_EXPORTS`, défaut `<données>/exports`.
    pub exports: PathBuf,
    /// Même dossier vu par l'IA du candidat (Docker : chemin sur la machine hôte) : `TAMIS_EXPORTS_HOTE`.
    pub exports_hote: Option<PathBuf>,
}

fn var(nom: &str) -> Option<String> {
    std::env::var(nom)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn oui(nom: &str) -> bool {
    matches!(var(nom).as_deref(), Some("1" | "oui" | "true" | "yes"))
}

/// Lit un secret : `NOM_FICHIER` (chemin) en priorité, sinon `NOM`.
fn secret(nom: &str) -> anyhow::Result<Option<Secret>> {
    if let Some(chemin) = var(&format!("{nom}_FICHIER")) {
        let valeur =
            std::fs::read_to_string(&chemin).with_context(|| format!("fichier secret de {nom} illisible"))?;
        return Ok(Some(Secret::new(&valeur)).filter(|s| !s.est_vide()));
    }
    Ok(var(nom).map(|v| Secret::new(&v)))
}

impl Config {
    /// Lit la configuration.
    pub fn depuis_environnement() -> anyhow::Result<Self> {
        let adresse = var("TAMIS_ADRESSE").unwrap_or_else(|| "127.0.0.1:8890".into());
        let donnees = PathBuf::from(var("TAMIS_DONNEES").unwrap_or_else(|| "donnees".into()));
        Ok(Self {
            adresse: adresse
                .parse()
                .context("TAMIS_ADRESSE invalide (ex. 127.0.0.1:8890)")?,
            base: donnees.join("tamis.sqlite"),
            cle_secrets: var("TAMIS_CLE_SECRETS").map_or_else(|| donnees.join("cle-secrets"), PathBuf::from),
            ancienne_cle: donnees.join("cle-secrets"),
            snapshot_demo: PathBuf::from(
                var("TAMIS_REJEU_FICHIER")
                    .unwrap_or_else(|| "exemples/snapshot-glassdoor-lyon-20.json".into()),
            ),
            api_brightdata: var("TAMIS_BRIGHTDATA_API")
                .unwrap_or_else(|| tamis_adaptateurs::sources::scraper::API.into()),
            imap: ServeurImap {
                hote: var("TAMIS_IMAP_SERVEUR").unwrap_or_else(|| "imap.gmail.com".into()),
                port: var("TAMIS_IMAP_PORT").and_then(|p| p.parse().ok()).unwrap_or(993),
                chiffrement: var("TAMIS_IMAP_CHIFFREMENT").as_deref() != Some("non"),
            },
            boite_demo: var("TAMIS_BOITE").as_deref() == Some("demo"),
            secours: Secours {
                brightdata_cle: secret("TAMIS_BRIGHTDATA_CLE")?,
                gmail_adresse: var("TAMIS_GMAIL_ADRESSE"),
                gmail_mot_de_passe: secret("TAMIS_GMAIL_MOT_DE_PASSE")?,
            },
            tarif_pour_mille_usd: var("TAMIS_TARIF_POUR_MILLE_USD")
                .and_then(|t| t.parse().ok())
                .unwrap_or(1.5),
            cv_initial: var("TAMIS_CV_INITIAL").map(PathBuf::from),
            collecte_au_demarrage: oui("TAMIS_COLLECTE_AU_DEMARRAGE"),
            exports: var("TAMIS_EXPORTS").map_or_else(|| donnees.join("exports"), PathBuf::from),
            exports_hote: var("TAMIS_EXPORTS_HOTE").map(PathBuf::from),
        })
    }
}
