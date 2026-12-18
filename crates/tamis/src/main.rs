//! Point d'entrée : lit la configuration, assemble, lance la commande.
//! `tamis` (serveur web), `tamis mcp` (MCP stdio), `tamis collecter`, `tamis sante`, `tamis faux-imap PORT`.

use anyhow::Context;
use tamis::{assemblage, config::Config};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Les journaux vont sur la sortie d'erreur : la sortie standard est réservée au protocole MCP.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("TAMIS_JOURNAL").unwrap_or_else(|_| "info".into()),
        )
        .init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = Config::depuis_environnement().context("configuration invalide")?;
    match args.first().map(String::as_str) {
        None | Some("serveur") => assemblage::servir_web(&config).await,
        Some("mcp") => assemblage::servir_mcp(&config).await,
        Some("collecter") => assemblage::collecter_une_fois(&config).await,
        Some("sante") => assemblage::sante(&config).await,
        Some("faux-imap") => {
            let port = args.get(1).and_then(|p| p.parse().ok()).unwrap_or(1143);
            assemblage::faux_imap(port).await
        }
        Some(autre) => {
            anyhow::bail!("commande inconnue « {autre} » (serveur, mcp, collecter, sante, faux-imap)")
        }
    }
}
