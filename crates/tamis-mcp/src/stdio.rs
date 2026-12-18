//! Transport stdio : un message JSON par ligne sur l'entrée standard,
//! une réponse par ligne sur la sortie standard. Les journaux vont sur la sortie d'erreur.

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::protocole::ServeurMcp;

/// Sert le protocole MCP sur stdin/stdout jusqu'à la fermeture de l'entrée.
pub async fn servir(serveur: ServeurMcp) -> std::io::Result<()> {
    let mut lignes = BufReader::new(tokio::io::stdin()).lines();
    let mut sortie = tokio::io::stdout();
    while let Some(ligne) = lignes.next_line().await? {
        if ligne.trim().is_empty() {
            continue;
        }
        if let Some(reponse) = serveur.traiter_texte(&ligne).await {
            let mut texte = reponse.to_string();
            texte.push('\n');
            sortie.write_all(texte.as_bytes()).await?;
            sortie.flush().await?;
        }
    }
    Ok(())
}
