//! Profil du candidat (import du CV) et critères de recherche. Tout
//! changement rejoue le tri automatique.

use std::sync::Arc;

use tamis_domaine::{Criteres, Profil, VersionCv};

use crate::acteur::{Acteur, Evenement};
use crate::erreur::Resultat;
use crate::formulation::{compter, Nom, Phrase};
use crate::horloge::horodatage;
use crate::ports::Depot;
use crate::tri::Tri;

/// « 20 offres triées », « aucune offre triée ».
fn retriees(n: usize) -> String {
    compter(n as u64, Nom::f("offre triée", "offres triées"))
}

/// Service du profil.
#[derive(Clone)]
pub struct Profils {
    pub(crate) depot: Arc<dyn Depot>,
    tri: Tri,
}

impl Profils {
    /// Crée le service.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>, tri: Tri) -> Self {
        Self { depot, tri }
    }

    /// Profil courant.
    pub async fn profil(&self) -> Resultat<Option<Profil>> {
        Ok(self.depot.profil().await?)
    }

    /// Versions du CV de base, de la plus ancienne à la plus récente. Un CV importé avant l'historique
    /// des versions apparaît comme version 1, sans date.
    pub async fn versions(&self) -> Resultat<Vec<VersionCv>> {
        let versions = self.depot.versions_cv().await?;
        if !versions.is_empty() {
            return Ok(versions);
        }
        Ok(self
            .depot
            .profil()
            .await?
            .map(|p| VersionCv {
                numero: 1,
                importe_le: String::new(),
                nom: p.nom,
                texte: p.texte,
            })
            .into_iter()
            .collect())
    }

    /// Critères courants.
    pub async fn criteres(&self) -> Resultat<Criteres> {
        Ok(self.depot.criteres().await?)
    }

    /// Importe un CV (texte ou markdown) et rejoue le tri.
    pub async fn importer_cv(&self, texte: &str, acteur: &Acteur) -> Resultat<Profil> {
        let profil = Profil::depuis_cv(texte)?;
        let versions = self.versions().await?;
        if versions.last().is_some_and(|v| v.texte == profil.texte) {
            return Ok(profil);
        }
        if self.depot.versions_cv().await?.is_empty() {
            // CV importé avant l'historique : on le conserve comme version 1.
            for v in &versions {
                self.depot.ajouter_version_cv(v).await?;
            }
        }
        let numero = versions.last().map_or(1, |v| v.numero + 1);
        self.depot
            .ajouter_version_cv(&VersionCv {
                numero,
                importe_le: horodatage(),
                nom: profil.nom.clone(),
                texte: profil.texte.clone(),
            })
            .await?;
        self.depot.enregistrer_profil(&profil).await?;
        self.refaire_fiche(&profil.texte, numero).await?;
        let n = self.tri.retrier_tout().await?;
        self.depot
            .noter(&Evenement::new(
                acteur,
                Phrase::passe(
                    acteur,
                    &format!("importé le CV de {} : {} à nouveau", profil.nom, retriees(n)),
                ),
                None,
            ))
            .await?;
        Ok(profil)
    }

    /// Remplace les critères et rejoue le tri.
    pub async fn changer_criteres(&self, criteres: Criteres, acteur: &Acteur) -> Resultat<Criteres> {
        let nettoyer = |v: Vec<String>| -> Vec<String> {
            v.into_iter()
                .map(|m| m.trim().to_string())
                .filter(|m| !m.is_empty())
                .take(50)
                .collect()
        };
        // Le mode se change à part (changer_mode) : il est conservé ici.
        let criteres = Criteres {
            mots_titre: nettoyer(criteres.mots_titre),
            mots_exclus: nettoyer(criteres.mots_exclus),
            lieux: nettoyer(criteres.lieux),
            mode: self.depot.criteres().await?.mode,
        };
        self.depot.enregistrer_criteres(&criteres).await?;
        let n = self.tri.retrier_tout().await?;
        self.depot
            .noter(&Evenement::new(
                acteur,
                Phrase::passe(
                    acteur,
                    &format!("changé {{tes}} critères : {} à nouveau", retriees(n)),
                ),
                None,
            ))
            .await?;
        Ok(criteres)
    }
}
