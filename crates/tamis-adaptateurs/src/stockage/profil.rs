//! Profil et critères dans SQLite (table `reglages`).

use async_trait::async_trait;
use rusqlite::{params, OptionalExtension};
use serde::de::DeserializeOwned;
use serde::Serialize;
use tamis_domaine::{Criteres, Profil, VersionCv};
use tamis_services::ports::{DepotProfil, ErreurDepot};

use super::{erreur_json, erreur_sqlite, SqliteDepot};

impl SqliteDepot {
    async fn reglage<T: DeserializeOwned + Send + 'static>(
        &self,
        cle: &'static str,
    ) -> Result<Option<T>, ErreurDepot> {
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

    async fn ecrire_reglage<T: Serialize>(&self, cle: &'static str, valeur: &T) -> Result<(), ErreurDepot> {
        let donnees = serde_json::to_string(valeur).map_err(|e| erreur_json(&e))?;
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
}

#[async_trait]
impl DepotProfil for SqliteDepot {
    async fn profil(&self) -> Result<Option<Profil>, ErreurDepot> {
        self.reglage("profil").await
    }

    async fn enregistrer_profil(&self, profil: &Profil) -> Result<(), ErreurDepot> {
        self.ecrire_reglage("profil", profil).await
    }

    async fn criteres(&self) -> Result<Criteres, ErreurDepot> {
        Ok(self.reglage("criteres").await?.unwrap_or_default())
    }

    async fn enregistrer_criteres(&self, criteres: &Criteres) -> Result<(), ErreurDepot> {
        self.ecrire_reglage("criteres", criteres).await
    }

    async fn versions_cv(&self) -> Result<Vec<VersionCv>, ErreurDepot> {
        self.avec(|c| {
            let mut requete = c
                .prepare("SELECT donnees FROM cv_versions ORDER BY numero")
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

    async fn ajouter_version_cv(&self, version: &VersionCv) -> Result<(), ErreurDepot> {
        let donnees = serde_json::to_string(version).map_err(|e| erreur_json(&e))?;
        let numero = version.numero;
        self.avec(move |c| {
            c.execute(
                "INSERT OR REPLACE INTO cv_versions (numero, donnees) VALUES (?1, ?2)",
                params![numero, donnees],
            )
            .map_err(|e| erreur_sqlite(&e))?;
            Ok(())
        })
        .await
    }
}
