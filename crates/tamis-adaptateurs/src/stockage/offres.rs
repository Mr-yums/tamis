//! Offres dans SQLite.

use async_trait::async_trait;
use rusqlite::{params, OptionalExtension};
use tamis_domaine::Offre;
use tamis_services::ports::{DepotOffres, ErreurDepot};

use super::{erreur_json, erreur_sqlite, SqliteDepot};

const SELECTION: &str =
    "SELECT o.donnees, EXISTS(SELECT 1 FROM brouillons b WHERE b.offre_id = o.id) FROM offres o";

fn lire(donnees: &str, a_brouillon: bool) -> Result<Offre, ErreurDepot> {
    let mut offre: Offre = serde_json::from_str(donnees).map_err(|e| erreur_json(&e))?;
    offre.a_brouillon = a_brouillon;
    Ok(offre)
}

#[async_trait]
impl DepotOffres for SqliteDepot {
    async fn offre(&self, id: &str) -> Result<Option<Offre>, ErreurDepot> {
        let id = id.to_string();
        self.avec(move |c| {
            let ligne: Option<(String, bool)> = c
                .query_row(&format!("{SELECTION} WHERE o.id = ?1"), params![id], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })
                .optional()
                .map_err(|e| erreur_sqlite(&e))?;
            ligne.map(|(d, b)| lire(&d, b)).transpose()
        })
        .await
    }

    async fn offres(&self) -> Result<Vec<Offre>, ErreurDepot> {
        self.avec(|c| {
            let mut requete = c
                .prepare(&format!("{SELECTION} ORDER BY o.premiere_vue DESC, o.rowid ASC"))
                .map_err(|e| erreur_sqlite(&e))?;
            let lignes = requete
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)))
                .map_err(|e| erreur_sqlite(&e))?;
            lignes
                .map(|l| l.map_err(|e| erreur_sqlite(&e)).and_then(|(d, b)| lire(&d, b)))
                .collect()
        })
        .await
    }

    async fn enregistrer_offre(&self, offre: &Offre) -> Result<(), ErreurDepot> {
        let donnees = serde_json::to_string(offre).map_err(|e| erreur_json(&e))?;
        let (id, colonne, vue) = (offre.id.clone(), offre.colonne.code(), offre.premiere_vue.clone());
        self.avec(move |c| {
            c.execute(
                "INSERT INTO offres (id, colonne, premiere_vue, donnees) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET colonne = excluded.colonne, donnees = excluded.donnees",
                params![id, colonne, vue, donnees],
            )
            .map_err(|e| erreur_sqlite(&e))?;
            Ok(())
        })
        .await
    }
}
