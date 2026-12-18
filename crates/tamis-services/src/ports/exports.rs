//! Port des exports : écrire un fichier (le CV en PDF) dans un dossier que l'IA du candidat peut lire,
//! pour qu'elle le joigne à un brouillon Gmail par RÉFÉRENCE de fichier, sans recopier le contenu.

use serde::Serialize;

/// Erreur d'écriture d'un export (message sans contenu utilisateur).
#[derive(Debug, Clone, thiserror::Error)]
#[error("{0}")]
pub struct ErreurExport(pub String);

/// Un fichier écrit dans le dossier des exports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FichierExporte {
    /// Chemin absolu tel que l'IA du candidat le voit (en Docker : le chemin sur la machine hôte).
    pub chemin: String,
    /// Empreinte SHA-256 du contenu, 64 caractères hexadécimaux minuscules.
    pub sha256: String,
    /// Taille en octets.
    pub taille_octets: u64,
}

/// Dossier des exports.
pub trait Exports: Send + Sync {
    /// Écrit `octets` sous `sous_dossier/nom` (le fichier précédent du même nom est remplacé) et
    /// supprime les exports trop anciens.
    ///
    /// # Errors
    /// Dossier impossible à créer, écriture refusée, nom non sûr.
    fn ecrire(&self, sous_dossier: &str, nom: &str, octets: &[u8]) -> Result<FichierExporte, ErreurExport>;
}
