//! Fusion d'une proposition dans la fiche : l'agent ne remplace jamais une saisie de l'utilisateur ;
//! l'utilisateur, lui, a toujours le dernier mot. Un nouveau CV garde les saisies de l'utilisateur.

use super::{Champ, FicheProfil, Origine, PropositionFiche, LISTES, LISTE_MAX};
use crate::erreur::ErreurDomaine;
use crate::texte::plier;

fn meme(a: &str, b: &str) -> bool {
    plier(a) == plier(b)
}

impl FicheProfil {
    /// Applique une proposition. `origine` = `Agent` (IA branchée) ou `Toi` (écran). Un nom de champ
    /// inconnu est refusé en entier (rien n'est appliqué).
    pub fn appliquer(
        &mut self,
        proposition: &PropositionFiche,
        origine: Origine,
        cv: &str,
    ) -> Result<(), ErreurDomaine> {
        let inconnu = proposition
            .champs
            .keys()
            .find(|k| self.champ(k).is_none())
            .or_else(|| proposition.listes.keys().find(|k| self.liste(k).is_none()));
        if let Some(nom) = inconnu {
            return Err(ErreurDomaine::RechercheInvalide(format!(
                "champ de profil inconnu : « {} »",
                crate::texte::couper(nom, 40)
            )));
        }
        for (nom, valeur) in &proposition.champs {
            if let Some(champ) = self.champ_mut(nom) {
                fusionner_champ(champ, valeur, origine, cv);
            }
        }
        for (nom, valeurs) in &proposition.listes {
            if let Some(liste) = self.liste_mut(nom) {
                *liste = fusionner_liste(liste, valeurs, origine, cv);
            }
        }
        Ok(())
    }

    /// Fiche tirée d'un nouveau CV, qui reprend les saisies de l'utilisateur de l'ancienne fiche.
    #[must_use]
    pub fn reprendre_saisies(mut self, ancienne: &FicheProfil, cv: &str) -> Self {
        for (nom, _) in super::CHAMPS {
            if let (Some(vieux), Some(neuf)) = (ancienne.champ(nom), self.champ_mut(nom)) {
                if vieux.origine == Origine::Toi {
                    *neuf = Champ::new(&vieux.valeur, Origine::Toi, cv);
                }
            }
        }
        for (nom, _) in LISTES {
            let saisies: Vec<Champ> = ancienne
                .liste(nom)
                .into_iter()
                .flatten()
                .filter(|c| c.origine == Origine::Toi)
                .map(|c| Champ::new(&c.valeur, Origine::Toi, cv))
                .collect();
            if let Some(liste) = self.liste_mut(nom) {
                for s in saisies {
                    if !liste.iter().any(|c| meme(&c.valeur, &s.valeur)) {
                        liste.push(s);
                    }
                }
                liste.truncate(LISTE_MAX);
            }
        }
        self
    }
}

fn fusionner_champ(champ: &mut Champ, valeur: &str, origine: Origine, cv: &str) {
    let valeur = valeur.trim();
    match origine {
        Origine::Toi if meme(valeur, &champ.valeur) => {}
        Origine::Toi if valeur.is_empty() => *champ = Champ::vide(),
        // L'agent ne remplace pas une saisie de l'utilisateur et n'efface rien.
        _ if champ.origine == Origine::Toi || valeur.is_empty() => {}
        _ if meme(valeur, &champ.valeur) => {}
        _ => *champ = Champ::new(valeur, origine, cv),
    }
}

fn fusionner_liste(actuelle: &[Champ], valeurs: &[String], origine: Origine, cv: &str) -> Vec<Champ> {
    let mut sortie: Vec<Champ> = match origine {
        // L'écran envoie la liste complète voulue.
        Origine::Toi => Vec::new(),
        // L'agent remplace ce qui vient des règles ou d'un agent, garde les saisies.
        _ => actuelle
            .iter()
            .filter(|c| c.origine == Origine::Toi)
            .cloned()
            .collect(),
    };
    for v in valeurs.iter().map(|v| v.trim()).filter(|v| !v.is_empty()) {
        if sortie.iter().any(|c| meme(&c.valeur, v)) {
            continue;
        }
        let existant = actuelle.iter().find(|c| meme(&c.valeur, v));
        sortie.push(match (origine, existant) {
            (Origine::Toi, Some(c)) => c.clone(),
            _ => Champ::new(v, origine, cv),
        });
    }
    sortie.truncate(LISTE_MAX);
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    const CV: &str = "# Camille Exemple\nData Engineer\n## Compétences\n- Python, SQL";

    fn proposition(champs: &[(&str, &str)], listes: &[(&str, &[&str])]) -> PropositionFiche {
        PropositionFiche {
            champs: champs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect(),
            listes: listes
                .iter()
                .map(|(k, v)| ((*k).into(), v.iter().map(|s| (*s).into()).collect()))
                .collect(),
        }
    }

    #[test]
    fn l_agent_ne_remplace_pas_une_saisie() {
        let mut f = super::super::extraire(CV);
        f.appliquer(
            &proposition(&[("titre", "Ingénieure data")], &[]),
            Origine::Toi,
            CV,
        )
        .expect("ok");
        f.appliquer(
            &proposition(&[("titre", "Data Engineer")], &[]),
            Origine::Agent,
            CV,
        )
        .expect("ok");
        assert_eq!(f.titre.valeur, "Ingénieure data");
        assert_eq!(f.titre.origine, Origine::Toi);
    }

    #[test]
    fn valeur_inventee_signalee() {
        let mut f = FicheProfil::default();
        f.appliquer(
            &proposition(&[], &[("competences", &["Python", "Kubernetes"])]),
            Origine::Agent,
            CV,
        )
        .expect("ok");
        assert!(f.competences[0].dans_cv);
        assert!(!f.competences[1].dans_cv);
        assert_eq!(f.hors_cv(), vec!["Compétences : Kubernetes".to_string()]);
    }

    #[test]
    fn champ_inconnu_refuse() {
        let mut f = FicheProfil::default();
        assert!(f
            .appliquer(&proposition(&[("salaire", "x")], &[]), Origine::Agent, CV)
            .is_err());
    }

    #[test]
    fn nouveau_cv_garde_les_saisies() {
        let mut ancienne = super::super::extraire(CV);
        ancienne
            .appliquer(
                &proposition(&[("lieu", "Nantes")], &[("langues", &["Anglais"])]),
                Origine::Toi,
                CV,
            )
            .expect("ok");
        let neuve = super::super::extraire(CV).reprendre_saisies(&ancienne, CV);
        assert_eq!(neuve.lieu.valeur, "Nantes");
        assert_eq!(neuve.langues.len(), 1);
    }
}
