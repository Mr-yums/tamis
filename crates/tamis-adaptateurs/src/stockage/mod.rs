//! Stockage SQLite. Toutes les requêtes passent par `spawn_blocking`.
//! Les agrégats sont rangés en JSON (colonne `donnees`), avec quelques colonnes indexées.

mod autres;
mod offres;
mod profil;
mod reglages;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rusqlite::{Connection, ErrorCode};
use tamis_services::ports::ErreurDepot;

const SCHEMA: &str = "
PRAGMA journal_mode = WAL;
CREATE TABLE IF NOT EXISTS offres (
    id TEXT PRIMARY KEY,
    colonne TEXT NOT NULL,
    premiere_vue TEXT NOT NULL,
    donnees TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS offres_colonne ON offres (colonne);
CREATE TABLE IF NOT EXISTS reglages (cle TEXT PRIMARY KEY, donnees TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS brouillons (offre_id TEXT PRIMARY KEY, donnees TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS collectes (id INTEGER PRIMARY KEY AUTOINCREMENT, donnees TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS journal (id INTEGER PRIMARY KEY AUTOINCREMENT, donnees TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS cv_versions (numero INTEGER PRIMARY KEY, donnees TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS secrets (nom TEXT PRIMARY KEY, nonce BLOB NOT NULL, chiffre BLOB NOT NULL);
";

/// Marque d'une erreur de disque (plein, illisible) : la connexion est rouverte à l'appel suivant.
const DISQUE: &str = "écriture ou lecture impossible sur le disque (disque plein ?)";

/// Stockage SQLite de Tamis (implémente tous les traits de `Depot`).
#[derive(Clone)]
pub struct SqliteDepot {
    connexion: Arc<Mutex<Connection>>,
    /// Fichier de la base (`None` en mémoire) : permet de rouvrir après une erreur de disque.
    chemin: Option<PathBuf>,
}

pub(crate) fn erreur_sqlite(e: &rusqlite::Error) -> ErreurDepot {
    let disque = matches!(
        e.sqlite_error_code(),
        Some(ErrorCode::SystemIoFailure | ErrorCode::DiskFull | ErrorCode::CannotOpen)
    );
    if disque {
        ErreurDepot(format!("base SQLite : {DISQUE} ; libère de la place puis réessaie ({e})"))
    } else {
        ErreurDepot(format!("base SQLite : {e}"))
    }
}

fn erreur_json(e: &serde_json::Error) -> ErreurDepot {
    ErreurDepot(format!("donnée stockée illisible : {e}"))
}

impl SqliteDepot {
    /// Ouvre (ou crée) la base. Le fichier est restreint au propriétaire (600).
    pub fn ouvrir(chemin: &Path) -> Result<Self, ErreurDepot> {
        if let Some(dossier) = chemin.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dossier).map_err(|e| ErreurDepot(format!("dossier de données : {e}")))?;
        }
        let connexion = Connection::open(chemin).map_err(|e| erreur_sqlite(&e))?;
        restreindre(chemin);
        let mut depot = Self::preparer(connexion)?;
        depot.chemin = Some(chemin.to_path_buf());
        Ok(depot)
    }

    /// Base en mémoire (tests).
    pub fn en_memoire() -> Result<Self, ErreurDepot> {
        Self::preparer(Connection::open_in_memory().map_err(|e| erreur_sqlite(&e))?)
    }

    fn regler(connexion: &Connection) -> Result<(), ErreurDepot> {
        connexion
            .busy_timeout(std::time::Duration::from_secs(5))
            .map_err(|e| erreur_sqlite(&e))?;
        connexion.execute_batch(SCHEMA).map_err(|e| erreur_sqlite(&e))
    }

    fn preparer(connexion: Connection) -> Result<Self, ErreurDepot> {
        Self::regler(&connexion)?;
        Ok(Self {
            connexion: Arc::new(Mutex::new(connexion)),
            chemin: None,
        })
    }

    /// Après une erreur de disque, une connexion SQLite peut rester inutilisable jusqu'au
    /// redémarrage : on la remplace par une neuve (si le disque le permet, sinon au prochain appel).
    fn rouvrir(connexion: &mut Connection, chemin: Option<&Path>) {
        let Some(chemin) = chemin else {
            return;
        };
        match Connection::open(chemin).map_err(|e| erreur_sqlite(&e)).and_then(|c| {
            Self::regler(&c)?;
            Ok(c)
        }) {
            Ok(neuve) => {
                *connexion = neuve;
                tracing::warn!("base SQLite rouverte après une erreur de disque");
            }
            Err(e) => tracing::warn!("base SQLite non rouverte : {e}"),
        }
    }

    /// Exécute une opération SQLite sur un thread bloquant.
    pub(crate) async fn avec<T, F>(&self, operation: F) -> Result<T, ErreurDepot>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> Result<T, ErreurDepot> + Send + 'static,
    {
        let connexion = self.connexion.clone();
        let chemin = self.chemin.clone();
        tokio::task::spawn_blocking(move || {
            let mut verrou = connexion
                .lock()
                .map_err(|_| ErreurDepot("verrou de la base empoisonné".into()))?;
            let resultat = operation(&verrou);
            if matches!(&resultat, Err(e) if e.0.contains(DISQUE)) {
                Self::rouvrir(&mut verrou, chemin.as_deref());
            }
            resultat
        })
        .await
        .map_err(|_| ErreurDepot("tâche de stockage interrompue".into()))?
    }
}

#[cfg(unix)]
fn restreindre(chemin: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Err(e) = std::fs::set_permissions(chemin, std::fs::Permissions::from_mode(0o600)) {
        tracing::warn!("droits du fichier de base non restreints : {e}");
    }
}

#[cfg(not(unix))]
fn restreindre(_chemin: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erreur_de_disque_dite_clairement() {
        let e = rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_IOERR),
            Some("disk I/O error".into()),
        );
        assert!(erreur_sqlite(&e).0.contains("disque plein ?"));
        let autre = rusqlite::Error::QueryReturnedNoRows;
        assert!(!erreur_sqlite(&autre).0.contains("disque"));
    }

    #[tokio::test]
    async fn connexion_rouverte_apres_une_erreur_de_disque() {
        let dossier = tempfile::tempdir().expect("dossier");
        let depot = SqliteDepot::ouvrir(&dossier.path().join("t.sqlite")).expect("base");
        // Table temporaire : propre à la connexion, elle disparaît si la connexion est remplacée.
        depot
            .avec(|c| c.execute_batch("CREATE TEMP TABLE marque (x)").map_err(|e| erreur_sqlite(&e)))
            .await
            .expect("table");
        let echec: Result<(), _> = depot
            .avec(|_| Err(ErreurDepot(format!("base SQLite : {DISQUE}"))))
            .await;
        assert!(echec.is_err());
        let existe = depot
            .avec(|c| {
                c.query_row("SELECT count(*) FROM temp.sqlite_master WHERE name = 'marque'", [], |r| {
                    r.get::<_, i64>(0)
                })
                .map_err(|e| erreur_sqlite(&e))
            })
            .await
            .expect("lecture");
        assert_eq!(existe, 0, "connexion neuve");
    }
}
