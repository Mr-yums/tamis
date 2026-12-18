//! Bibliothèque de documents : CV de base (versions), CV adaptés et lettres. Lecture avec mise en
//! évidence de ce qui a été adapté, édition, téléchargement. La suppression reste humaine.

use std::collections::HashMap;

use serde_json::{json, Value};
use tamis_domaine::diff::comparer;
use tamis_domaine::{
    Brouillon, BrouillonPropose, Colonne, Document, EtatDocument, Offre, RefDocument, TypeDocument, VersionCv,
};

use crate::acteur::Acteur;
use crate::brouillons::{Brouillons, Suppression};
use crate::erreur::{ErreurService, Resultat};
use crate::profils::Profils;
use crate::tableau::Tableau;

/// Service des documents (vue sur profil + brouillons).
#[derive(Clone)]
pub struct Documents {
    brouillons: Brouillons,
    profils: Profils,
    tableau: Tableau,
}

/// Fichier prêt à télécharger.
#[derive(Debug, Clone)]
pub struct Fichier {
    /// Nom proposé.
    pub nom: String,
    /// Type MIME.
    pub mime: &'static str,
    /// Contenu.
    pub contenu: String,
}

fn nom_sur(texte: &str) -> String {
    let s: String = texte
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    s.split('-')
        .filter(|m| !m.is_empty())
        .take(8)
        .collect::<Vec<_>>()
        .join("-")
}

fn fiche_cv_base(v: &VersionCv, actuelle: u32) -> Document {
    Document {
        id: RefDocument::CvBase(v.numero).id(),
        genre: TypeDocument::CvBase,
        genre_libelle: TypeDocument::CvBase.libelle(),
        titre: format!("{} · version {}", v.nom, v.numero),
        offre_id: None,
        offre_titre: None,
        entreprise: None,
        date: v.importe_le.clone(),
        etat: if v.numero == actuelle {
            EtatDocument::Actuel
        } else {
            EtatDocument::Ancien
        },
        alertes: vec![],
        dossier: None,
    }
}

fn fiche_brouillon(
    genre: TypeDocument,
    b: &Brouillon,
    offre: Option<&Offre>,
    alertes: Vec<String>,
) -> Document {
    let r = match genre {
        TypeDocument::Lettre => RefDocument::Lettre(b.offre_id.clone()),
        _ => RefDocument::CvAdapte(b.offre_id.clone()),
    };
    let etat = if offre.is_some_and(|o| o.colonne == Colonne::Envoyee) {
        EtatDocument::Envoye
    } else if b.depose_le.is_some() {
        EtatDocument::Depose
    } else {
        EtatDocument::Brouillon
    };
    Document {
        id: r.id(),
        genre,
        genre_libelle: genre.libelle(),
        titre: match genre {
            TypeDocument::Lettre => b.contenu.objet.clone(),
            _ => format!(
                "CV adapté · {}",
                offre.map_or("offre retirée", |o| o.brute.titre.as_str())
            ),
        },
        offre_id: Some(b.offre_id.clone()),
        offre_titre: Some(offre.map_or_else(|| "Offre retirée".into(), |o| o.brute.titre.clone())),
        entreprise: offre.map(|o| o.brute.entreprise.clone()),
        date: b.maj.clone(),
        etat,
        alertes,
        dossier: b.dossier.clone(),
    }
}

impl Documents {
    /// Crée le service.
    #[must_use]
    pub fn new(brouillons: Brouillons, profils: Profils, tableau: Tableau) -> Self {
        Self {
            brouillons,
            profils,
            tableau,
        }
    }

    async fn offres(&self) -> Resultat<HashMap<String, Offre>> {
        Ok(self
            .tableau
            .lister(None)
            .await?
            .into_iter()
            .map(|o| (o.id.clone(), o))
            .collect())
    }

    /// Toute la bibliothèque, les plus récents d'abord.
    pub async fn lister(&self) -> Resultat<Vec<Document>> {
        let versions = self.profils.versions().await?;
        let actuelle = versions.last().map_or(0, |v| v.numero);
        let profil = self.profils.profil().await?;
        let offres = self.offres().await?;
        let mut docs: Vec<Document> = Vec::new();
        for b in self.brouillons.tous().await? {
            let o = offres.get(&b.offre_id);
            let (a_cv, a_lettre) = profil.as_ref().map_or((vec![], vec![]), |p| {
                (b.contenu.alertes_cv(p), b.contenu.alertes_lettre(p))
            });
            docs.push(fiche_brouillon(TypeDocument::CvAdapte, &b, o, a_cv));
            docs.push(fiche_brouillon(TypeDocument::Lettre, &b, o, a_lettre));
        }
        docs.extend(versions.iter().map(|v| fiche_cv_base(v, actuelle)));
        docs.sort_by(|a, b| b.date.cmp(&a.date));
        Ok(docs)
    }

    fn lire_ref(id: &str) -> Resultat<RefDocument> {
        RefDocument::lire(id).ok_or_else(|| ErreurService::Introuvable(format!("document {id}")))
    }

    async fn brouillon(&self, offre_id: &str) -> Resultat<Brouillon> {
        self.brouillons
            .lire(offre_id)
            .await?
            .ok_or_else(|| ErreurService::Introuvable(format!("brouillon de l'offre {offre_id}")))
    }

    /// Un document : fiche, texte, et pour un CV adapté la comparaison avec le CV de base actuel.
    pub async fn lire(&self, id: &str) -> Resultat<Value> {
        let r = Self::lire_ref(id)?;
        let fiche = self
            .lister()
            .await?
            .into_iter()
            .find(|d| d.id == id)
            .ok_or_else(|| ErreurService::Introuvable(format!("document {id}")))?;
        let versions = self.profils.versions().await?;
        let base = versions.last();
        let (texte, diff, base_numero, destinataire) = match &r {
            RefDocument::CvBase(n) => {
                let v = versions
                    .iter()
                    .find(|v| v.numero == *n)
                    .ok_or_else(|| ErreurService::Introuvable(format!("document {id}")))?;
                (v.texte.clone(), None, None, None)
            }
            RefDocument::CvAdapte(o) => {
                let b = self.brouillon(o).await?;
                let diff = base.map(|v| comparer(&v.texte, &b.contenu.cv_adapte));
                (
                    b.contenu.cv_adapte,
                    diff,
                    base.map(|v| v.numero),
                    b.contenu.destinataire,
                )
            }
            RefDocument::Lettre(o) => {
                let b = self.brouillon(o).await?;
                (b.contenu.lettre, None, None, b.contenu.destinataire)
            }
        };
        Ok(json!({
            "document": fiche,
            "texte": texte,
            "diff": diff,
            "base_version": base_numero,
            "destinataire": destinataire,
        }))
    }

    /// Modifie le texte d'un document. CV de base : nouvelle version (l'ancienne est conservée).
    pub async fn modifier(&self, id: &str, texte: &str, acteur: &Acteur) -> Resultat<Value> {
        match Self::lire_ref(id)? {
            RefDocument::CvBase(_) => {
                self.profils.importer_cv(texte, acteur).await?;
                let n = self.profils.versions().await?.last().map_or(1, |v| v.numero);
                self.lire(&RefDocument::CvBase(n).id()).await
            }
            RefDocument::CvAdapte(o) => {
                let b = self.brouillon(&o).await?;
                let propose = BrouillonPropose {
                    cv_adapte: texte.to_string(),
                    ..b.contenu
                };
                self.brouillons.enregistrer(&o, propose, acteur).await?;
                self.lire(id).await
            }
            RefDocument::Lettre(o) => {
                let b = self.brouillon(&o).await?;
                let propose = BrouillonPropose {
                    lettre: texte.to_string(),
                    ..b.contenu
                };
                self.brouillons.enregistrer(&o, propose, acteur).await?;
                self.lire(id).await
            }
        }
    }

    /// Supprime un document : le brouillon entier (CV adapté + lettre) de l'offre. Le CV de base se
    /// remplace par un nouvel import, il ne se supprime pas.
    pub async fn supprimer(&self, id: &str, acteur: &Acteur) -> Resultat<Suppression> {
        match Self::lire_ref(id)? {
            RefDocument::CvBase(_) => Err(ErreurService::Refus(
                "le CV de base ne se supprime pas : importe une nouvelle version".into(),
            )),
            RefDocument::CvAdapte(o) | RefDocument::Lettre(o) => self.brouillons.supprimer(&o, acteur).await,
        }
    }

    /// Fichier à télécharger (`md` ou `txt`).
    pub async fn telecharger(&self, id: &str, format: &str) -> Resultat<Fichier> {
        let lu = self.lire(id).await?;
        let texte = lu["texte"].as_str().unwrap_or_default().to_string();
        let titre = lu["document"]["titre"].as_str().unwrap_or("document");
        let (extension, mime) = match format {
            "txt" => ("txt", "text/plain; charset=utf-8"),
            _ => ("md", "text/markdown; charset=utf-8"),
        };
        Ok(Fichier {
            nom: format!("{}.{extension}", nom_sur(titre)),
            mime,
            contenu: texte,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::nom_sur;

    #[test]
    fn nom_de_fichier_sur() {
        assert_eq!(
            nom_sur("CV adapté · Data Engineer / Lyon"),
            "CV-adapté-Data-Engineer-Lyon"
        );
    }
}
