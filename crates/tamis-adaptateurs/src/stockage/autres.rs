//! Brouillons, collectes et journal dans SQLite.

use async_trait::async_trait;
use rusqlite::{params, OptionalExtension};
use serde::de::DeserializeOwned;
use tamis_domaine::Brouillon;
use tamis_services::ports::{DepotBrouillons, DepotCollectes, ErreurDepot, Journal};
use tamis_services::{Evenement, RapportCollecte};

use super::{erreur_json, erreur_sqlite, SqliteDepot};

impl SqliteDepot {
    async fn ajouter(&self, table: &'static str, donnees: String) -> Result<(), ErreurDepot> {
        self.avec(move |c| {
            c.execute(
                &format!("INSERT INTO {table} (donnees) VALUES (?1)"),
                params![donnees],
            )
            .map_err(|e| erreur_sqlite(&e))?;
            Ok(())
        })
        .await
    }

    async fn derniers<T: DeserializeOwned + Send + 'static>(
        &self,
        table: &'static str,
        limite: usize,
    ) -> Result<Vec<T>, ErreurDepot> {
        let limite = i64::try_from(limite).unwrap_or(i64::MAX);
        self.avec(move |c| {
            let mut requete = c
                .prepare(&format!("SELECT donnees FROM {table} ORDER BY id DESC LIMIT ?1"))
                .map_err(|e| erreur_sqlite(&e))?;
            let lignes = requete
                .query_map(params![limite], |r| r.get::<_, String>(0))
                .map_err(|e| erreur_sqlite(&e))?;
            lignes
                .map(|l| {
                    l.map_err(|e| erreur_sqlite(&e))
                        .and_then(|d| serde_json::from_str(&d).map_err(|e| erreur_json(&e)))
                })
                .collect()
        })
        .await
    }
}

#[async_trait]
impl DepotBrouillons for SqliteDepot {
    async fn brouillon(&self, offre_id: &str) -> Result<Option<Brouillon>, ErreurDepot> {
        let id = offre_id.to_string();
        self.avec(move |c| {
            let donnees: Option<String> = c
                .query_row(
                    "SELECT donnees FROM brouillons WHERE offre_id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| erreur_sqlite(&e))?;
            donnees
                .map(|d| serde_json::from_str(&d).map_err(|e| erreur_json(&e)))
                .transpose()
        })
        .await
    }

    async fn enregistrer_brouillon(&self, brouillon: &Brouillon) -> Result<(), ErreurDepot> {
        let donnees = serde_json::to_string(brouillon).map_err(|e| erreur_json(&e))?;
        let id = brouillon.offre_id.clone();
        self.avec(move |c| {
            c.execute(
                "INSERT INTO brouillons (offre_id, donnees) VALUES (?1, ?2)
                 ON CONFLICT(offre_id) DO UPDATE SET donnees = excluded.donnees",
                params![id, donnees],
            )
            .map_err(|e| erreur_sqlite(&e))?;
            Ok(())
        })
        .await
    }

    async fn brouillons(&self) -> Result<Vec<Brouillon>, ErreurDepot> {
        self.avec(|c| {
            let mut requete = c
                .prepare("SELECT donnees FROM brouillons")
                .map_err(|e| erreur_sqlite(&e))?;
            let lignes = requete
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|e| erreur_sqlite(&e))?;
            lignes
                .map(|l| {
                    l.map_err(|e| erreur_sqlite(&e))
                        .and_then(|d| serde_json::from_str(&d).map_err(|e| erreur_json(&e)))
                })
                .collect()
        })
        .await
    }

    async fn supprimer_brouillon(&self, offre_id: &str) -> Result<(), ErreurDepot> {
        let id = offre_id.to_string();
        self.avec(move |c| {
            c.execute("DELETE FROM brouillons WHERE offre_id = ?1", params![id])
                .map_err(|e| erreur_sqlite(&e))?;
            Ok(())
        })
        .await
    }
}

#[async_trait]
impl DepotCollectes for SqliteDepot {
    async fn enregistrer_collecte(&self, rapport: &RapportCollecte) -> Result<(), ErreurDepot> {
        let donnees = serde_json::to_string(rapport).map_err(|e| erreur_json(&e))?;
        self.ajouter("collectes", donnees).await
    }

    async fn collectes(&self) -> Result<Vec<RapportCollecte>, ErreurDepot> {
        self.derniers("collectes", 10_000).await
    }
}

#[async_trait]
impl Journal for SqliteDepot {
    async fn noter(&self, evenement: &Evenement) -> Result<(), ErreurDepot> {
        let donnees = serde_json::to_string(evenement).map_err(|e| erreur_json(&e))?;
        self.ajouter("journal", donnees).await
    }

    async fn journal(&self, limite: usize) -> Result<Vec<Evenement>, ErreurDepot> {
        self.derniers("journal", limite).await
    }
}
