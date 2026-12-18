//! Recherche de collecte : ce que l'utilisateur veut collecter (poste, lieu, nombre d'offres, filtres).
//! Seuls les champs que le jeu de données accepte réellement partent chez le fournisseur ; les autres
//! filtres s'appliquent APRÈS COUP sur les offres reçues et sont étiquetés comme tels.

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::criteres::contient_mot;
use crate::erreur::ErreurDomaine;
use crate::mode::Mode;
use crate::offre::OffreBrute;
use crate::texte::{couper, plier};

/// Nombre d'offres visé par défaut.
pub const NOMBRE_PAR_DEFAUT: u32 = 25;

/// Fraîcheur demandée. Ni le jeu Glassdoor (valeurs de `date_posted` non documentées) ni ses données
/// (aucun champ de date de publication) ne permettent aujourd'hui de l'appliquer : elle est refusée si demandée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Fraicheur {
    /// Pas de filtre.
    #[default]
    #[serde(rename = "toutes")]
    Toutes,
    /// Moins de 24 heures.
    #[serde(rename = "24h")]
    Jour,
    /// Moins de 7 jours.
    #[serde(rename = "7j")]
    Semaine,
    /// Moins de 30 jours.
    #[serde(rename = "30j")]
    Mois,
}

/// Type de contrat, détecté dans le texte de l'offre (filtre après coup).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Contrat {
    /// Contrat à durée indéterminée.
    Cdi,
    /// Contrat à durée déterminée.
    Cdd,
    /// Indépendant, freelance, portage.
    Freelance,
    /// Intérim.
    Interim,
    /// Stage.
    Stage,
    /// Alternance, apprentissage.
    Alternance,
}

impl Contrat {
    /// Tous les contrats, dans l'ordre d'affichage.
    pub const TOUS: [Contrat; 6] = [
        Contrat::Cdi,
        Contrat::Cdd,
        Contrat::Freelance,
        Contrat::Interim,
        Contrat::Stage,
        Contrat::Alternance,
    ];

    /// Libellé lisible.
    #[must_use]
    pub fn libelle(self) -> &'static str {
        match self {
            Contrat::Cdi => "CDI",
            Contrat::Cdd => "CDD",
            Contrat::Freelance => "Freelance",
            Contrat::Interim => "Intérim",
            Contrat::Stage => "Stage",
            Contrat::Alternance => "Alternance",
        }
    }

    fn motif(self) -> &'static str {
        match self {
            Contrat::Cdi => r"\bcdi\b|duree indeterminee|permanent contract",
            Contrat::Cdd => r"\bcdd\b|duree determinee|fixed[- ]term",
            Contrat::Freelance => r"freelance|\bindependant|portage salarial|\bfree[- ]lance",
            Contrat::Interim => r"\binterim\b|\binterimaire",
            Contrat::Stage => r"\bstage\b|\bstagiaire|\binternship",
            Contrat::Alternance => r"alternance|\balternant|apprentissage|\bapprenti",
        }
    }
}

/// Contrats mentionnés dans un texte (titre + description).
#[must_use]
pub fn detecter_contrats(texte: &str) -> Vec<Contrat> {
    let plie = plier(texte);
    Contrat::TOUS
        .into_iter()
        .filter(|c| Regex::new(c.motif()).is_ok_and(|r| r.is_match(&plie)))
        .collect()
}

/// Ce que l'utilisateur veut collecter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recherche {
    /// Poste ou mots-clés.
    pub mots_cles: String,
    /// Lieu (ville, région).
    #[serde(default)]
    pub lieu: String,
    /// Code pays (ex. « FR »).
    #[serde(default = "pays_par_defaut")]
    pub pays: String,
    /// Nombre d'offres visé (plafond par recherche chez le fournisseur).
    #[serde(default = "nombre_par_defaut")]
    pub nombre: u32,
    /// Fraîcheur souhaitée.
    #[serde(default)]
    pub fraicheur: Fraicheur,
    /// Types de contrat acceptés (vide = tous).
    #[serde(default)]
    pub contrats: Vec<Contrat>,
    /// Emploi ou missions freelance : oriente la requête et les sites visés.
    #[serde(default)]
    pub mode: Mode,
}

fn pays_par_defaut() -> String {
    "FR".into()
}

fn nombre_par_defaut() -> u32 {
    NOMBRE_PAR_DEFAUT
}

/// Mots sans valeur de recherche.
const MOTS_VIDES: [&str; 12] = [
    "de", "du", "des", "la", "le", "les", "et", "en", "a", "h", "f", "un",
];

/// Racine simple d'un mot (masculin/féminin, pluriel) pour la recherche locale.
fn racine(mot: &str) -> &str {
    for fin in ["euses", "euse", "eurs", "eur", "rices", "rice", "es", "s"] {
        if let Some(r) = mot.strip_suffix(fin) {
            if r.chars().count() >= 4 {
                return r;
            }
        }
    }
    mot
}

impl Recherche {
    /// Nettoie et valide ; `plafond` borne le nombre d'offres.
    pub fn valider(mut self, plafond: u32) -> Result<Self, ErreurDomaine> {
        self.mots_cles = couper(self.mots_cles.trim(), 120);
        self.lieu = couper(self.lieu.trim(), 80);
        self.pays = self.pays.trim().to_uppercase();
        if self.mots_cles.is_empty() {
            return Err(ErreurDomaine::RechercheInvalide(
                "renseigne un poste ou des mots-clés avant de collecter".into(),
            ));
        }
        if self.pays.len() != 2 || !self.pays.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(ErreurDomaine::RechercheInvalide(
                "code pays sur deux lettres (ex. FR)".into(),
            ));
        }
        if self.nombre == 0 || self.nombre > plafond.max(1) {
            return Err(ErreurDomaine::RechercheInvalide(format!(
                "nombre d'offres entre 1 et {} (plafond réglable dans Réglages)",
                plafond.max(1)
            )));
        }
        if self.fraicheur != Fraicheur::Toutes {
            return Err(ErreurDomaine::RechercheInvalide(
                "filtre de fraîcheur indisponible : le jeu de données ne fournit pas de champ « date de publication »"
                    .into(),
            ));
        }
        self.contrats.dedup();
        Ok(self)
    }

    /// Résumé lisible (« data · Lyon · 25 offres · CDI, Freelance »).
    #[must_use]
    pub fn resume(&self) -> String {
        format!("{} · {} offres", self.intitule(), self.nombre)
    }

    /// Intitulé court, sans le nombre visé : « data · Lyon · CDI » (« · freelance » en mode freelance).
    #[must_use]
    pub fn intitule(&self) -> String {
        let mut morceaux = vec![self.mots_cles.clone()];
        if self.mode == Mode::Freelance {
            morceaux.push("freelance".into());
        }
        if !self.lieu.is_empty() {
            morceaux.push(self.lieu.clone());
        }
        if !self.contrats.is_empty() {
            let c: Vec<&str> = self.contrats.iter().map(|c| c.libelle()).collect();
            morceaux.push(c.join(", "));
        }
        morceaux.join(" · ")
    }

    /// Filtre LOCAL (mode démo) : tous les mots-clés dans le titre ou le texte, et le lieu dans le lieu.
    #[must_use]
    pub fn correspond(&self, offre: &OffreBrute) -> bool {
        let contenu = plier(&format!("{} {}", offre.titre, offre.texte));
        let mots_ok = plier(&self.mots_cles)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|m| !m.is_empty() && !MOTS_VIDES.contains(m))
            .all(|m| {
                let r = racine(m);
                contient_mot(&contenu, m)
                    || contenu
                        .split(|c: char| !c.is_alphanumeric())
                        .any(|mot| mot.starts_with(r))
            });
        let lieu_ok = self.lieu.is_empty() || plier(&offre.lieu).contains(&plier(&self.lieu));
        mots_ok && lieu_ok
    }

    /// Le lieu lu dans l'offre est celui de la recherche (un lieu non lu ne contredit rien). Constaté le
    /// 14/12/2026 : « développeur Rust » Bordeaux → annonce à Lille. Signalé, jamais retiré (une
    /// commune voisine ne contient pas le nom de la ville).
    #[must_use]
    pub fn lieu_accepte(&self, offre: &OffreBrute) -> bool {
        self.lieu.trim().is_empty()
            || offre.lieu.trim().is_empty()
            || plier(&offre.lieu).contains(&plier(self.lieu.trim()))
    }

    /// Filtre APRÈS COUP sur le type de contrat : une offre qui n'en mentionne aucun est gardée
    /// (on ne sait pas), une offre qui n'en mentionne que d'autres est retirée.
    #[must_use]
    pub fn contrat_accepte(&self, offre: &OffreBrute) -> bool {
        if self.contrats.is_empty() {
            return true;
        }
        let trouves = detecter_contrats(&format!("{}\n{}", offre.titre, offre.texte));
        trouves.is_empty() || trouves.iter().any(|c| self.contrats.contains(c))
    }
}

/// Recherche enregistrée et nommée, relançable en un clic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RechercheEnregistree {
    /// Identifiant stable.
    pub id: String,
    /// Nom choisi (ex. « Data Lyon »).
    pub nom: String,
    /// Critères.
    pub recherche: Recherche,
    /// Création (RFC 3339).
    pub creee_le: String,
    /// Dernier lancement (RFC 3339).
    #[serde(default)]
    pub lancee_le: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offre(titre: &str, lieu: &str, texte: &str) -> OffreBrute {
        OffreBrute {
            id_source: "1".into(),
            source: "t".into(),
            titre: titre.into(),
            entreprise: "E".into(),
            lieu: lieu.into(),
            texte: texte.into(),
            url: String::new(),
            lien_candidature: None,
            salaire: None,
        }
    }

    fn recherche(mots: &str, lieu: &str) -> Recherche {
        Recherche {
            mots_cles: mots.into(),
            lieu: lieu.into(),
            pays: "FR".into(),
            nombre: 10,
            fraicheur: Fraicheur::Toutes,
            contrats: vec![],
            mode: Mode::Emploi,
        }
    }

    #[test]
    fn filtre_local_mots_et_lieu() {
        let o = offre("Développeuse Data", "Lyon (69)", "Python et SQL, CDI.");
        assert!(recherche("développeur data", "lyon").correspond(&o));
        assert!(!recherche("data", "Paris").correspond(&o));
        assert!(!recherche("java", "").correspond(&o));
    }

    #[test]
    fn contrats_detectes_et_filtres() {
        let o = offre("Data Engineer", "Lyon", "Poste en CDI, télétravail partiel.");
        assert_eq!(detecter_contrats(&o.texte), vec![Contrat::Cdi]);
        let mut r = recherche("data", "");
        r.contrats = vec![Contrat::Freelance];
        assert!(!r.contrat_accepte(&o));
        let muette = offre("Data", "Lyon", "Rien sur le contrat.");
        assert!(r.contrat_accepte(&muette));
    }

    #[test]
    fn validation() {
        assert!(recherche("", "Lyon").valider(100).is_err());
        let mut r = recherche("data", "");
        r.nombre = 500;
        assert!(r.clone().valider(100).is_err());
        r.nombre = 50;
        assert!(r.clone().valider(100).is_ok());
        r.fraicheur = Fraicheur::Semaine;
        assert!(r.valider(100).is_err());
    }

    #[test]
    fn lieu_lu_compare_au_lieu_recherche() {
        let r: Recherche = serde_json::from_str(r#"{"mots_cles":"rust","lieu":"Bordeaux"}"#).expect("recherche");
        assert!(!r.lieu_accepte(&offre("Développeur Rust", "Lille (Villeneuve d'Ascq)", "Rust")));
        assert!(r.lieu_accepte(&offre("Développeur Rust", "Bordeaux (33)", "Rust")));
        assert!(r.lieu_accepte(&offre("Développeur Rust", "", "Rust")), "lieu non lu : rien à signaler");
    }
}
