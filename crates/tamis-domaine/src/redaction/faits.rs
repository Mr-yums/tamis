//! Faits non appuyés : dans un texte rédigé (lettre, message, CV adapté), tout nombre, tout nom propre
//! et toute compétence connue doit se retrouver dans les sources permises (CV, offre). Sinon c'est une
//! affirmation inventée. Règle simple et vérifiable, volontairement stricte : dans le doute, on bloque.

use std::sync::LazyLock;

use regex::Regex;

use crate::texte::plier;
use crate::vocabulaire::competences_trouvees;

/// Nombre maximal de faits listés (au-delà, le texte est à reprendre).
const MAX_FAITS: usize = 8;

/// Dates écrites en toutes lettres ou en chiffres : jamais un fait sur le candidat.
static DATE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b\d{1,2}(?:er)?\s+(?:janvier|f[ée]vrier|mars|avril|mai|juin|juillet|ao[uû]t|septembre|octobre|novembre|d[ée]cembre)(?:\s+\d{4})?\b|\b\d{1,2}/\d{1,2}/\d{2,4}\b",
    )
    .ok()
});

/// Durée d'un échange proposé (« 20 minutes ») : une politesse, pas un fait sur le candidat.
static DUREE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)\b\d{1,3}\s?(?:min\b|minutes\b)").ok());

/// Liens et adresses : leurs morceaux ne sont pas des noms propres.
static LIEN: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)\bhttps?://\S*[^\s.,;:!?)»]|\bwww\.\S*[^\s.,;:!?)»]|[^\s@]+@[^\s@]+\.[^\s.,;:!?)»]+")
        .ok()
});

static NOMBRE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\d+(?:[.,]\d+)?").ok());

/// Mots à majuscule de la langue courante d'une lettre (formules, civilités).
const COURANTS: &[&str] = &[
    "madame",
    "monsieur",
    "bonjour",
    "cordialement",
    "bien",
    "objet",
    "candidature",
    "cv",
    "pj",
    "rh",
    "h/f",
    "f/h",
    "hello",
    "dear",
    "ia",
];

/// Un fait du texte que les sources n'appuient pas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaitNonAppuye {
    /// Le mot ou le nombre en cause, tel qu'écrit.
    pub fait: String,
    /// Nature : « nombre », « nom propre », « compétence ».
    pub nature: &'static str,
}

impl FaitNonAppuye {
    /// Phrase lisible pour l'agent ou le candidat.
    #[must_use]
    pub fn phrase(&self, ou: &str) -> String {
        format!(
            "{} « {} » absent {ou} : affirmation non appuyée.",
            self.nature, self.fait
        )
    }
}

/// Mots du texte source, pliés, pour une recherche mot à mot.
fn mots(texte_plie: &str) -> Vec<&str> {
    texte_plie
        .split(|c: char| !(c.is_alphanumeric() || c == '+' || c == '#'))
        .filter(|m| !m.is_empty())
        .collect()
}

fn sans_dates_ni_liens(texte: &str) -> String {
    let mut t = texte.to_string();
    for motif in [&*DATE, &*DUREE, &*LIEN].into_iter().flatten() {
        t = motif.replace_all(&t, " ").into_owned();
    }
    t
}

/// Termine un mot : le garde s'il porte une majuscule hors début de phrase, ou une majuscule interne.
fn fin_mot(mot: &mut String, debut: &mut bool, sortie: &mut Vec<String>) {
    if mot.is_empty() {
        return;
    }
    let majuscule_interne = mot.chars().skip(1).any(char::is_uppercase);
    let initiale = mot.chars().next().is_some_and(char::is_uppercase);
    if mot.chars().count() >= 2 && ((initiale && !*debut) || majuscule_interne) {
        sortie.push(std::mem::take(mot));
    }
    mot.clear();
    *debut = false;
}

/// Mots écrits avec une majuscule ailleurs qu'en début de phrase ou de ligne, et sigles.
fn noms_propres(texte: &str) -> Vec<String> {
    let mut sortie = Vec::new();
    let mut debut = true;
    let mut mot = String::new();
    for c in texte.chars() {
        if c.is_alphanumeric() || (!mot.is_empty() && (c == '+' || c == '#')) {
            mot.push(c);
            continue;
        }
        fin_mot(&mut mot, &mut debut, &mut sortie);
        if matches!(
            c,
            '.' | '!' | '?' | '\n' | ':' | '«' | '"' | '(' | '•' | '—' | '–'
        ) {
            debut = true;
        } else if c == '-' || c == '*' || c == '#' {
            // Puce ou titre Markdown en tête de ligne : le mot suivant reste un début.
        } else if !c.is_whitespace() && c != '\'' && c != '’' {
            debut = false;
        }
    }
    fin_mot(&mut mot, &mut debut, &mut sortie);
    sortie
}

/// Faits de `texte` absents de toutes les `sources` (nombres, noms propres, compétences connues).
#[must_use]
pub fn faits_non_appuyes(texte: &str, sources: &[&str]) -> Vec<FaitNonAppuye> {
    let sources_pliees = plier(&sources.join("\n"));
    let connus: std::collections::HashSet<&str> = mots(&sources_pliees).into_iter().collect();
    let nombres_connus: std::collections::HashSet<String> = NOMBRE
        .as_ref()
        .map(|n| {
            n.find_iter(&sources_pliees)
                .map(|m| m.as_str().replace(',', "."))
                .collect()
        })
        .unwrap_or_default();
    let propre = sans_dates_ni_liens(texte);
    let mut faits: Vec<FaitNonAppuye> = Vec::new();
    let mut ajouter = |fait: String, nature: &'static str| {
        if !faits.iter().any(|f| plier(&f.fait) == plier(&fait)) {
            faits.push(FaitNonAppuye { fait, nature });
        }
    };
    if let Some(n) = NOMBRE.as_ref() {
        for m in n.find_iter(&propre) {
            if !nombres_connus.contains(&m.as_str().replace(',', ".")) {
                ajouter(m.as_str().to_string(), "nombre");
            }
        }
    }
    for nom in noms_propres(&propre) {
        let plie = plier(&nom);
        let morceaux = mots(&plie);
        let inconnu = morceaux
            .iter()
            .any(|m| !connus.contains(m) && !COURANTS.contains(m));
        if inconnu && !morceaux.iter().all(|m| m.chars().all(|c| c.is_ascii_digit())) {
            ajouter(nom, "nom propre");
        }
    }
    for terme in competences_trouvees(&plier(&propre)) {
        if !terme.present_dans(&sources_pliees) {
            ajouter(terme.libelle.to_string(), "compétence");
        }
    }
    faits.truncate(MAX_FAITS);
    faits
}

#[cfg(test)]
mod tests {
    use super::*;

    const CV: &str = "Inès Garnier\nDéveloppeuse Python — 5 ans d'expérience\nLumen Analytics, Lyon : 40 pipelines Airflow.";
    const OFFRE: &str = "eXalt recrute un développeur Python à Lyon, 3 à 7 ans d'expérience.";

    #[test]
    fn affirmation_inventee_detectee() {
        let faits = faits_non_appuyes(
            "Je suis experte Python certifiée depuis 12 ans chez Google.",
            &[CV, OFFRE],
        );
        let noms: Vec<&str> = faits.iter().map(|f| f.fait.as_str()).collect();
        assert!(noms.contains(&"12"), "{noms:?}");
        assert!(noms.contains(&"Google"), "{noms:?}");
        assert!(!noms.contains(&"Python"));
    }

    #[test]
    fn lettre_fidele_acceptee() {
        let lettre = "Madame, Monsieur,\n\nChez eXalt, vous cherchez un développeur Python à Lyon. \
                      Chez Lumen Analytics, j'ai conçu 40 pipelines Airflow en 5 ans.\n\nBien cordialement,\nInès Garnier";
        assert_eq!(faits_non_appuyes(lettre, &[CV, OFFRE]), vec![]);
    }

    #[test]
    fn competence_en_minuscules_detectee() {
        let faits = faits_non_appuyes("j'ai aussi déployé sur kubernetes.", &[CV]);
        assert_eq!(faits.len(), 1);
        assert_eq!(faits[0].nature, "compétence");
    }

    #[test]
    fn dates_et_liens_ignores() {
        let texte = "Lyon, le 14 décembre 2026. Voir https://Exemple.org/Page ou contact@Societe.fr. Visio de 20 minutes ?";
        assert_eq!(faits_non_appuyes(texte, &[CV]), vec![]);
    }

    #[test]
    fn debut_de_phrase_et_puces_ignores() {
        let texte = "Bonjour,\n- Conception de pipelines.\n## Expériences\nPour Lumen Analytics.";
        assert_eq!(faits_non_appuyes(texte, &[CV]), vec![]);
    }
}
