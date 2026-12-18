//! Tri automatique sans IA : pré-filtre + extraction des exigences par
//! règles. Rejoué quand le CV ou les critères changent.

use std::sync::Arc;

use tamis_domaine::extraction::extraire;
use tamis_domaine::page::en_tete;
use tamis_domaine::porte::reverifier;
use tamis_domaine::{Colonne, Criteres, Offre, OffreBrute, Profil};

use crate::erreur::Resultat;
use crate::ports::Depot;

/// Construit une offre neuve à partir d'une offre brute : pré-filtre, extraction, colonne initiale.
#[must_use]
pub fn nouvelle_offre(brute: OffreBrute, profil: Option<&Profil>, criteres: &Criteres, jour: &str) -> Offre {
    let prefiltre = criteres.prefiltrer(&brute);
    let extraction = extraire(&brute.texte, profil);
    let colonne = if prefiltre.passe {
        Colonne::ALire
    } else {
        Colonne::Ecartees
    };
    Offre {
        id: brute.id(),
        brute,
        premiere_vue: jour.to_string(),
        colonne,
        prefiltre,
        extraction,
        appreciation: None,
        a_brouillon: false,
        deplacee_par_humain: false,
    }
}

/// Recalcule le tri automatique d'une offre existante, sans toucher aux décisions de l'humain.
#[must_use]
pub fn retrier(mut offre: Offre, profil: Option<&Profil>, criteres: &Criteres) -> Offre {
    reparer_entete(&mut offre.brute);
    offre.prefiltre = criteres.prefiltrer(&offre.brute);
    offre.extraction = extraire(&offre.brute.texte, profil);
    if let (Some(a), Some(p)) = (offre.appreciation.take(), profil) {
        offre.appreciation = Some(reverifier(a, &p.texte));
    }
    let automatique = matches!(offre.colonne, Colonne::ALire | Colonne::Ecartees);
    if automatique && !offre.deplacee_par_humain {
        if offre.appreciation.is_none() {
            offre.colonne = if offre.prefiltre.passe {
                Colonne::ALire
            } else {
                Colonne::Ecartees
            };
        } else if !offre.prefiltre.passe {
            // Déjà appréciée mais écartée par le pré-filtre (ex. page illisible repérée après coup) :
            // elle ne reste pas dans « À lire » comme une offre.
            offre.colonne = Colonne::Ecartees;
        }
    }
    offre
}

/// Page web déjà collectée : intitulé, entreprise et lieu relus dans la page (les anciennes collectes
/// les prenaient dans le titre Google, ex. entreprise « IA Lyon (69) en CDI »). La 1re ligne du texte
/// lu est le titre de la page, qui reprend celui du résultat Google. Rien n'est remplacé par du vide.
fn reparer_entete(brute: &mut OffreBrute) {
    if brute.source != "web" || brute.texte.is_empty() {
        return;
    }
    let tete = brute.texte.lines().next().unwrap_or_default().trim();
    // La 1re ligne ne sert que si elle parle du même poste (sinon : titre du site, « Recherche emploi »).
    let meme_poste = !tete.starts_with('#') && {
        let plie = tamis_domaine::texte::plier(tete);
        tamis_domaine::texte::plier(&brute.titre)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|m| m.chars().count() >= 4 && !matches!(*m, "offre" | "emploi" | "poste"))
            .all(|m| plie.contains(m))
    };
    let resultat = if meme_poste { tete } else { brute.titre.as_str() };
    let e = en_tete(&brute.texte, resultat);
    for (champ, lu) in [(&mut brute.titre, e.titre), (&mut brute.entreprise, e.entreprise), (&mut brute.lieu, e.lieu)] {
        if !lu.trim().is_empty() {
            *champ = lu;
        }
    }
}

/// Service de tri.
#[derive(Clone)]
pub struct Tri {
    depot: Arc<dyn Depot>,
}

impl Tri {
    /// Crée le service.
    #[must_use]
    pub fn new(depot: Arc<dyn Depot>) -> Self {
        Self { depot }
    }

    /// Rejoue le tri automatique sur toutes les offres ; renvoie le nombre d'offres retraitées.
    pub async fn retrier_tout(&self) -> Resultat<usize> {
        let profil = self.depot.profil().await?;
        let criteres = self.depot.criteres().await?;
        let offres = self.depot.offres().await?;
        let total = offres.len();
        for offre in offres {
            let offre = retrier(offre, profil.as_ref(), &criteres);
            self.depot.enregistrer_offre(&offre).await?;
        }
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entete_d_une_ancienne_collecte_web_relu_dans_la_page() {
        let mut b = OffreBrute {
            id_source: "1".into(),
            source: "web".into(),
            titre: "Offre emploi Développeur Python".into(),
            entreprise: "IA Lyon (69) en CDI".into(),
            lieu: String::new(),
            texte: "Offre emploi Développeur Python - IA Lyon (69) en CDI - Niji | Jobintree\n\n\
                    # Développeur Python - IA H/F \\- Niji\n\nPython, CDI.".into(),
            url: String::new(),
            lien_candidature: None,
            salaire: None,
        };
        reparer_entete(&mut b);
        assert_eq!((b.titre.as_str(), b.entreprise.as_str()), ("Développeur Python - IA H/F", "Niji"));
        let mut g = b.clone();
        g.source = "glassdoor".into();
        g.titre = "Data Engineer".into();
        reparer_entete(&mut g);
        assert_eq!(g.titre, "Data Engineer", "seules les pages web sont relues");
        // Coquille de site : sa 1re ligne n'est pas le poste, l'intitulé reste.
        let mut apec = b.clone();
        apec.titre = "Développeur Python (IA addict)".into();
        apec.entreprise = String::new();
        apec.texte = "Recherche emploi | Apec\n\n## Vous avez déjà un compte ?".into();
        reparer_entete(&mut apec);
        assert_eq!(apec.titre, "Développeur Python (IA addict)");
    }
}
