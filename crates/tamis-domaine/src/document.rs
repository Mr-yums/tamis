//! Documents du candidat : le CV de base (versions successives) et, pour chaque offre, le CV adapté et
//! la lettre du brouillon. Un document n'existe pas « en soi » : il est une vue sur ces données.

use serde::{Deserialize, Serialize};

/// Version importée du CV de base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionCv {
    /// Numéro (1 = premier import).
    pub numero: u32,
    /// Date d'import (RFC 3339) ; vide si importé avant l'historique des versions.
    pub importe_le: String,
    /// Nom du candidat lu dans le CV.
    pub nom: String,
    /// Texte intégral.
    pub texte: String,
}

/// Type de document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeDocument {
    /// CV de base importé.
    CvBase,
    /// CV adapté à une offre.
    CvAdapte,
    /// Lettre courte pour une offre.
    Lettre,
}

impl TypeDocument {
    /// Libellé lisible.
    #[must_use]
    pub fn libelle(self) -> &'static str {
        match self {
            TypeDocument::CvBase => "CV de base",
            TypeDocument::CvAdapte => "CV adapté",
            TypeDocument::Lettre => "Lettre",
        }
    }
}

/// État d'un document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EtatDocument {
    /// Version courante du CV de base.
    Actuel,
    /// Ancienne version du CV de base (conservée).
    Ancien,
    /// Brouillon local, pas encore déposé.
    Brouillon,
    /// Déposé dans le dossier Brouillons de la boîte (rien n'est envoyé).
    Depose,
    /// L'humain a indiqué l'avoir envoyé lui-même.
    Envoye,
}

/// Référence d'un document, lue depuis son identifiant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefDocument {
    /// Version n du CV de base.
    CvBase(u32),
    /// CV adapté d'une offre.
    CvAdapte(String),
    /// Lettre d'une offre.
    Lettre(String),
}

impl RefDocument {
    /// Lit un identifiant (`cv-base-3`, `cv-<offre>`, `lettre-<offre>`).
    #[must_use]
    pub fn lire(id: &str) -> Option<Self> {
        if let Some(n) = id.strip_prefix("cv-base-") {
            return n.parse().ok().map(RefDocument::CvBase);
        }
        if let Some(o) = id.strip_prefix("lettre-").filter(|o| !o.is_empty()) {
            return Some(RefDocument::Lettre(o.to_string()));
        }
        id.strip_prefix("cv-")
            .filter(|o| !o.is_empty())
            .map(|o| RefDocument::CvAdapte(o.to_string()))
    }

    /// Identifiant texte.
    #[must_use]
    pub fn id(&self) -> String {
        match self {
            RefDocument::CvBase(n) => format!("cv-base-{n}"),
            RefDocument::CvAdapte(o) => format!("cv-{o}"),
            RefDocument::Lettre(o) => format!("lettre-{o}"),
        }
    }
}

/// Fiche d'un document dans la bibliothèque.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Document {
    /// Identifiant.
    pub id: String,
    /// Type.
    pub genre: TypeDocument,
    /// Libellé du type.
    pub genre_libelle: &'static str,
    /// Titre affiché.
    pub titre: String,
    /// Offre liée.
    pub offre_id: Option<String>,
    /// Intitulé de l'offre liée (« Offre retirée » si elle n'existe plus).
    pub offre_titre: Option<String>,
    /// Entreprise.
    pub entreprise: Option<String>,
    /// Dernière modification ou import.
    pub date: String,
    /// État.
    pub etat: EtatDocument,
    /// Alertes de contrôle.
    pub alertes: Vec<String>,
    /// Dossier de dépôt, si déposé.
    pub dossier: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::RefDocument;

    #[test]
    fn identifiants_aller_retour() {
        for r in [
            RefDocument::CvBase(2),
            RefDocument::CvAdapte("glassdoor-1".into()),
            RefDocument::Lettre("glassdoor-1".into()),
        ] {
            assert_eq!(RefDocument::lire(&r.id()), Some(r));
        }
        assert_eq!(RefDocument::lire("cv-"), None);
        assert_eq!(RefDocument::lire("x"), None);
    }
}
