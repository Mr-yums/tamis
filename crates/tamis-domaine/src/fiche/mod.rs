//! Fiche de profil : ce que Tamis retient du CV sous forme structurée (identité, titre, compétences,
//! expériences…), relisible et corrigeable à l'écran. Chaque valeur dit d'où elle vient (règles, agent,
//! toi) et si ses mots figurent dans le CV : une valeur absente du CV est signalée, jamais cachée.
//! Le CV reste la seule source des preuves ; la fiche sert à préparer la recherche et la rédaction.

mod fusion;
mod regles;

use serde::{Deserialize, Serialize};

use crate::texte::{couper, plier};

pub use regles::extraire;

/// Longueur maximale d'une valeur.
pub const VALEUR_MAX: usize = 600;
/// Nombre maximal d'éléments par liste.
pub const LISTE_MAX: usize = 40;

/// Qui a donné une valeur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Origine {
    /// Extraction par règles, sans IA.
    #[default]
    Regles,
    /// Proposée par l'agent IA branché (MCP).
    Agent,
    /// Saisie ou corrigée par l'utilisateur.
    Toi,
}

/// Une valeur de la fiche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Champ {
    /// Texte de la valeur.
    pub valeur: String,
    /// Provenance.
    pub origine: Origine,
    /// Tous les mots significatifs de la valeur figurent dans le CV.
    pub dans_cv: bool,
}

impl Champ {
    /// Crée une valeur et vérifie ses mots dans le CV.
    #[must_use]
    pub fn new(valeur: &str, origine: Origine, cv: &str) -> Self {
        let valeur = couper(valeur.trim(), VALEUR_MAX);
        let dans_cv = mots_dans_cv(&valeur, cv);
        Self {
            valeur,
            origine,
            dans_cv,
        }
    }

    /// Valeur vide.
    #[must_use]
    pub fn vide() -> Self {
        Self {
            valeur: String::new(),
            origine: Origine::Regles,
            dans_cv: true,
        }
    }

    /// La valeur est vide.
    #[must_use]
    pub fn est_vide(&self) -> bool {
        self.valeur.is_empty()
    }
}

impl Default for Champ {
    fn default() -> Self {
        Self::vide()
    }
}

/// Vrai si chaque mot significatif (3 lettres ou plus, chiffres compris) de `valeur` apparaît dans le
/// CV, sans accents ni casse. Une valeur vide est vraie (rien à prouver).
#[must_use]
pub fn mots_dans_cv(valeur: &str, cv: &str) -> bool {
    let cv: Vec<String> = plier(cv)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| !m.is_empty())
        .map(str::to_string)
        .collect();
    plier(valeur)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| significatif(m))
        .all(|m| cv.iter().any(|mot| mot == m))
}

/// Mot qui compte pour la vérification : 3 lettres ou plus, ou un nombre (année, code postal).
fn significatif(mot: &str) -> bool {
    mot.chars().count() >= 3 || (!mot.is_empty() && mot.chars().all(|c| c.is_ascii_digit()))
}

/// La fiche complète.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct FicheProfil {
    /// Prénom et nom.
    pub nom: Champ,
    /// Titre ou poste visé (« Data Engineer »).
    pub titre: Champ,
    /// Ville ou région.
    pub lieu: Champ,
    /// Adresse e-mail.
    pub email: Champ,
    /// Téléphone.
    pub telephone: Champ,
    /// Résumé en quelques lignes.
    pub resume: Champ,
    /// Compétences.
    pub competences: Vec<Champ>,
    /// Expériences (une ligne lisible chacune : poste, entreprise, dates).
    pub experiences: Vec<Champ>,
    /// Formations et diplômes.
    pub formations: Vec<Champ>,
    /// Langues.
    pub langues: Vec<Champ>,
    /// Version du CV de base dont la fiche est tirée.
    #[serde(default)]
    pub cv_version: u32,
    /// Dernière proposition d'un agent IA (« L'agent Claude, 14/12/2026 à 18:05 »), sinon absente.
    #[serde(default)]
    pub proposee_par: Option<String>,
}

/// Noms des champs simples, dans l'ordre d'affichage, avec leur libellé.
pub const CHAMPS: [(&str, &str); 6] = [
    ("nom", "Nom"),
    ("titre", "Titre ou poste visé"),
    ("lieu", "Ville ou région"),
    ("email", "E-mail"),
    ("telephone", "Téléphone"),
    ("resume", "Résumé"),
];

/// Noms des listes, avec leur libellé.
pub const LISTES: [(&str, &str); 4] = [
    ("competences", "Compétences"),
    ("experiences", "Expériences"),
    ("formations", "Formations"),
    ("langues", "Langues"),
];

impl FicheProfil {
    /// Champ simple par son nom.
    #[must_use]
    pub fn champ(&self, nom: &str) -> Option<&Champ> {
        Some(match nom {
            "nom" => &self.nom,
            "titre" => &self.titre,
            "lieu" => &self.lieu,
            "email" => &self.email,
            "telephone" => &self.telephone,
            "resume" => &self.resume,
            _ => return None,
        })
    }

    pub(crate) fn champ_mut(&mut self, nom: &str) -> Option<&mut Champ> {
        Some(match nom {
            "nom" => &mut self.nom,
            "titre" => &mut self.titre,
            "lieu" => &mut self.lieu,
            "email" => &mut self.email,
            "telephone" => &mut self.telephone,
            "resume" => &mut self.resume,
            _ => return None,
        })
    }

    /// Liste par son nom.
    #[must_use]
    pub fn liste(&self, nom: &str) -> Option<&Vec<Champ>> {
        Some(match nom {
            "competences" => &self.competences,
            "experiences" => &self.experiences,
            "formations" => &self.formations,
            "langues" => &self.langues,
            _ => return None,
        })
    }

    pub(crate) fn liste_mut(&mut self, nom: &str) -> Option<&mut Vec<Champ>> {
        Some(match nom {
            "competences" => &mut self.competences,
            "experiences" => &mut self.experiences,
            "formations" => &mut self.formations,
            "langues" => &mut self.langues,
            _ => return None,
        })
    }

    /// Libellés des champs et listes restés vides : à compléter par l'utilisateur.
    #[must_use]
    pub fn a_completer(&self) -> Vec<&'static str> {
        let simples = CHAMPS
            .iter()
            .filter(|(nom, _)| self.champ(nom).is_some_and(Champ::est_vide))
            .map(|(_, libelle)| *libelle);
        let listes = LISTES
            .iter()
            .filter(|(nom, _)| self.liste(nom).is_some_and(Vec::is_empty))
            .map(|(_, libelle)| *libelle);
        simples.chain(listes).collect()
    }

    /// Libellés des valeurs dont les mots ne sont pas dans le CV (hors saisies de l'utilisateur).
    #[must_use]
    pub fn hors_cv(&self) -> Vec<String> {
        let simples = CHAMPS.iter().filter_map(|(nom, libelle)| {
            self.champ(nom)
                .filter(|c| !c.dans_cv && c.origine != Origine::Toi)
                .map(|c| format!("{libelle} : {}", c.valeur))
        });
        let listes = LISTES.iter().flat_map(|(nom, libelle)| {
            self.liste(nom)
                .into_iter()
                .flatten()
                .filter(|c| !c.dans_cv && c.origine != Origine::Toi)
                .map(move |c| format!("{libelle} : {}", c.valeur))
        });
        simples.chain(listes).collect()
    }
}

/// Proposition de fiche (agent IA ou écran) : des textes, sans provenance ; un champ absent n'est pas
/// touché, une chaîne vide efface (écran seulement).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropositionFiche {
    /// Champs simples (nom → valeur).
    #[serde(default)]
    pub champs: std::collections::BTreeMap<String, String>,
    /// Listes (nom → valeurs).
    #[serde(default)]
    pub listes: std::collections::BTreeMap<String, Vec<String>>,
}
