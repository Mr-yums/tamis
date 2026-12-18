//! Réglages non secrets (table `reglages`, valeurs JSON).

use async_trait::async_trait;
use rusqlite::{params, OptionalExtension};
use serde_json::Value;
use tamis_services::ports::{DepotReglages, ErreurDepot};

use super::{erreur_json, erreur_sqlite, SqliteDepot};

#[async_trait]
impl DepotReglages for SqliteDepot {
    async fn valeur(&self, cle: &str) -> Result<Option<Value>, ErreurDepot> {
        let cle = cle.to_string();
        self.avec(move |c| {
            let donnees: Option<String> = c
                .query_row("SELECT donnees FROM reglages WHERE cle = ?1", params![cle], |r| {
                    r.get(0)
                })
                .optional()
                .map_err(|e| erreur_sqlite(&e))?;
            donnees
                .map(|d| serde_json::from_str(&d).map_err(|e| erreur_json(&e)))
                .transpose()
        })
        .await
    }

    async fn ecrire_valeur(&self, cle: &str, valeur: &Value) -> Result<(), ErreurDepot> {
        let (cle, donnees) = (cle.to_string(), valeur.to_string());
        self.avec(move |c| {
            c.execute(
                "INSERT INTO reglages (cle, donnees) VALUES (?1, ?2)
                 ON CONFLICT(cle) DO UPDATE SET donnees = excluded.donnees",
                params![cle, donnees],
            )
            .map_err(|e| erreur_sqlite(&e))?;
            Ok(())
        })
        .await
    }

    async fn effacer_valeur(&self, cle: &str) -> Result<(), ErreurDepot> {
        let cle = cle.to_string();
        self.avec(move |c| {
            c.execute("DELETE FROM reglages WHERE cle = ?1", params![cle])
                .map_err(|e| erreur_sqlite(&e))?;
            Ok(())
        })
        .await
    }
}
