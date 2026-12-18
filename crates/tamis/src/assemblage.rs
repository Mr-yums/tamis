//! Branche les adaptateurs choisis par la configuration et lance le
//! serveur web, le serveur MCP stdio ou une collecte.

use std::sync::Arc;

use anyhow::Context;
use tamis_adaptateurs::boites::faux_imap::FauxImap;
use tamis_adaptateurs::boites::BoiteMemoire;
use tamis_adaptateurs::coffre::CoffreChiffre;
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::exports::DossierExports;
use tamis_adaptateurs::stockage::SqliteDepot;
use tamis_services::collecte::DemandeCollecte;
use tamis_services::ports::Boite;
use tamis_services::{Acteur, Application};

use crate::config::Config;

/// Construit l'application à partir de la configuration.
pub fn application(config: &Config) -> anyhow::Result<Application> {
    let sqlite = SqliteDepot::ouvrir(&config.base).context("ouverture de la base")?;
    tamis_adaptateurs::coffre::demenager_cle(&config.ancienne_cle, &config.cle_secrets)
        .context("déménagement de la clé de chiffrement")?;
    let coffre = CoffreChiffre::ouvrir(sqlite.clone(), &config.cle_secrets).context("ouverture du coffre")?;
    let boite_imposee: Option<Arc<dyn Boite>> = config
        .boite_demo
        .then(|| Arc::new(BoiteMemoire::default()) as Arc<dyn Boite>);
    let connecteurs = ConnecteursReels {
        snapshot_demo: config.snapshot_demo.clone(),
        api_brightdata: config.api_brightdata.clone(),
        google: tamis_adaptateurs::sources::redirection::GOOGLE.into(),
        imap: config.imap.clone(),
        boite_imposee,
    };
    Ok(Application::new(
        Arc::new(sqlite),
        Arc::new(coffre),
        Arc::new(connecteurs),
        config.secours.clone(),
        config.tarif_pour_mille_usd,
    )
    .avec_exports(Arc::new(DossierExports::new(
        config.exports.clone(),
        config.exports_hote.clone(),
    ))))
}

/// Démonstration : CV initial et première collecte si la base est vide. Les exigences par règles sont
/// recalculées à chaque démarrage (les règles d'extraction ont pu changer depuis l'enregistrement).
async fn amorcer(app: &Application, config: &Config) -> anyhow::Result<()> {
    let n = app.tri.retrier_tout().await.context("recalcul des exigences par règles")?;
    tracing::info!("{n} offres retriées au démarrage");
    if let Some(chemin) = &config.cv_initial {
        if app.profils.profil().await?.is_none() {
            let texte = tokio::fs::read_to_string(chemin)
                .await
                .context("CV initial illisible")?;
            app.profils.importer_cv(&texte, &Acteur::Systeme).await?;
        }
    }
    if config.collecte_au_demarrage && app.tableau.lister(None).await?.is_empty() {
        if let Err(e) = app
            .collecte
            .collecter(DemandeCollecte::default(), &Acteur::Systeme)
            .await
        {
            tracing::warn!("première collecte en échec : {e}");
        }
    }
    Ok(())
}

/// Lance le serveur web (interface + API + MCP HTTP).
pub async fn servir_web(config: &Config) -> anyhow::Result<()> {
    let app = application(config)?;
    amorcer(&app, config).await?;
    let ecouteur = tokio::net::TcpListener::bind(config.adresse)
        .await
        .with_context(|| format!("écoute impossible sur {}", config.adresse))?;
    tracing::info!("Tamis écoute sur http://{}", config.adresse);
    axum::serve(ecouteur, tamis_http::routeur(app))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .context("serveur web arrêté sur erreur")
}

/// Lance le serveur MCP sur stdin/stdout.
pub async fn servir_mcp(config: &Config) -> anyhow::Result<()> {
    let app = application(config)?;
    tamis_mcp::stdio::servir(tamis_mcp::ServeurMcp::new(app))
        .await
        .context("MCP stdio interrompu")
}

/// Une collecte de démonstration (snapshot complet, gratuit), puis sortie. Les collectes payantes se
/// lancent depuis l'interface (confirmation du coût) ou par un agent sous plafond.
pub async fn collecter_une_fois(config: &Config) -> anyhow::Result<()> {
    let app = application(config)?;
    let r = app
        .collecte
        .collecter(DemandeCollecte::default(), &Acteur::Systeme)
        .await?;
    eprintln!("{} : {}", r.source, r.bilan);
    Ok(())
}

/// Vérifie que le serveur web répond (sonde de santé du conteneur, sans curl).
pub async fn sante(config: &Config) -> anyhow::Result<()> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let cible = std::net::SocketAddr::from(([127, 0, 0, 1], config.adresse.port()));
    let mut flux = tokio::net::TcpStream::connect(cible)
        .await
        .context("serveur injoignable")?;
    flux.write_all(b"GET /api/etat HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n")
        .await?;
    let mut debut = [0u8; 12];
    flux.read_exact(&mut debut).await.context("réponse vide")?;
    anyhow::ensure!(debut.ends_with(b" 200"), "le serveur ne répond pas 200");
    Ok(())
}

/// Faux serveur IMAP local (recette du dépôt de brouillons, sans vrai compte).
pub async fn faux_imap(port: u16) -> anyhow::Result<()> {
    let ecouteur = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    eprintln!("Faux IMAP sur 127.0.0.1:{port} (identifiants : demo@example.com / demo-demo-demo-demo)");
    FauxImap::new("demo@example.com", "demo-demo-demo-demo")
        .servir(ecouteur)
        .await;
    Ok(())
}
