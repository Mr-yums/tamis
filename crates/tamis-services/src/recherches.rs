//! Recherches enregistrées : nommées (« Data Lyon »), relançables en un clic.

use std::sync::Arc;

use serde_json::json;
use tamis_domaine::{Recherche, RechercheEnregistree};

use crate::erreur::{ErreurService, Resultat};
use crate::horloge::horodatage;
use crate::ports::Depot;

const CLE: &str = "recherches";
const MAX: usize = 50;

/// Service des recherches enregistrées.
#[derive(Clone)]
pub struct Recherches {
    depot: Arc<dyn Depot>,
}

/// Identifiant lisible et stable tiré du nom.
fn identifiant(nom: &str) -> String {
    let s: String = tamis_domaine::texte::plier(nom)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let s = s
        .split('-')
        .filter(|m| !m.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if s.is_empty() {
        "recherche".into()
    } else {
        s
    }
}

impl Recherches {
    /// Crée le service.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>) -> Self {
        Self { depot }
    }

    /// Toutes les recherches enregistrées.
    ///
    /// Une liste illisible est une erreur, jamais une liste vide : sinon le prochain enregistrement
    /// écraserait en silence toutes les recherches du candidat.
    pub async fn lister(&self) -> Resultat<Vec<RechercheEnregistree>> {
        match self.depot.valeur(CLE).await? {
            None => Ok(Vec::new()),
            Some(v) => serde_json::from_value(v).map_err(|_| {
                ErreurService::Stockage("recherches enregistrées illisibles : rien n'a été modifié".into())
            }),
        }
    }

    async fn ecrire(&self, liste: &[RechercheEnregistree]) -> Resultat<()> {
        self.depot.ecrire_valeur(CLE, &json!(liste)).await?;
        Ok(())
    }

    /// Une recherche par identifiant.
    pub async fn lire(&self, id: &str) -> Resultat<RechercheEnregistree> {
        self.lister()
            .await?
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| ErreurService::Introuvable(format!("recherche {id}")))
    }

    /// Enregistre (ou met à jour, même nom) une recherche déjà validée.
    pub async fn enregistrer(&self, nom: &str, recherche: Recherche) -> Resultat<RechercheEnregistree> {
        let nom = tamis_domaine::texte::couper(nom.trim(), 60);
        if nom.is_empty() {
            return Err(ErreurService::Refus(
                "donne un nom à la recherche (ex. « Data Lyon »)".into(),
            ));
        }
        let mut liste = self.lister().await?;
        let id = identifiant(&nom);
        if let Some(r) = liste.iter_mut().find(|r| r.id == id) {
            r.nom = nom;
            r.recherche = recherche;
            let r = r.clone();
            self.ecrire(&liste).await?;
            return Ok(r);
        }
        if liste.len() >= MAX {
            return Err(ErreurService::Refus(format!(
                "{MAX} recherches au plus : supprimes-en une"
            )));
        }
        let r = RechercheEnregistree {
            id,
            nom,
            recherche,
            creee_le: horodatage(),
            lancee_le: None,
        };
        liste.push(r.clone());
        self.ecrire(&liste).await?;
        Ok(r)
    }

    /// Note le dernier lancement.
    pub async fn marquer_lancee(&self, id: &str) -> Resultat<()> {
        let mut liste = self.lister().await?;
        if let Some(r) = liste.iter_mut().find(|r| r.id == id) {
            r.lancee_le = Some(horodatage());
            self.ecrire(&liste).await?;
        }
        Ok(())
    }

    /// Supprime une recherche.
    pub async fn supprimer(&self, id: &str) -> Resultat<()> {
        let mut liste = self.lister().await?;
        let avant = liste.len();
        liste.retain(|r| r.id != id);
        if liste.len() == avant {
            return Err(ErreurService::Introuvable(format!("recherche {id}")));
        }
        self.ecrire(&liste).await
    }
}

#[cfg(test)]
mod tests {
    use super::identifiant;

    #[test]
    fn identifiant_lisible() {
        assert_eq!(identifiant("Data Lyon"), "data-lyon");
        assert_eq!(identifiant("Développeur · Été"), "developpeur-ete");
        assert_eq!(identifiant("!!"), "recherche");
    }
}
