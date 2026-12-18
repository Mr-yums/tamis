//! Découpe le texte d'une offre en segments courts (phrases, puces, lignes
//! « Libellé : … »), même quand la source a perdu ses retours à la ligne (texte LinkedIn aplati).
//! Chaque segment est une tranche exacte du texte d'origine : rien n'est réécrit.

use crate::texte::plier;
use crate::vocabulaire::VOCABULAIRE;

/// Au-delà de cette longueur, une ligne est considérée comme aplatie (puces collées).
const LIGNE_APLATIE: usize = 200;
/// Nombre maximal de mots d'un libellé « Libellé : ».
const MOTS_LIBELLE: usize = 3;
/// Petits mots après lesquels une majuscule ne commence pas une nouvelle puce (« en Python »).
const MOTS_OUTILS: &[&str] = &[
    "a", "au", "aux", "avec", "chez", "dans", "de", "des", "du", "en", "et", "la", "le", "les", "ou", "par",
    "pour", "sur", "un", "une", "vers", "via", "the", "and", "or", "of", "in", "with",
];
const PUCES: &[&str] = &["•", "●", "▪", "◦", "·", "-", "–", "—", "*", "✓", "✔", "→", "➢", "►"];

/// Un segment : tranche du texte d'origine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment<'a> {
    /// Texte exact (puces de tête retirées).
    pub texte: &'a str,
    /// Le segment s'ouvre sur un libellé « Libellé : … » (stack, prérequis…).
    pub libelle: bool,
    /// Index de la ligne d'origine.
    pub ligne: usize,
}

/// Mot et sa position (octets) dans la ligne.
#[derive(Debug, Clone, Copy)]
struct Mot<'a> {
    debut: usize,
    texte: &'a str,
}

/// Fin de phrase collée au mot suivant (« (lu).Compétences ») : position (octets) où couper, après
/// le point. Jamais dans un nombre (« 3.10 »), un sigle (« S.A. ») ou un nom (« Node.js »).
fn point_colle(mot: &str) -> Option<usize> {
    let c: Vec<(usize, char)> = mot.char_indices().collect();
    (1..c.len().saturating_sub(2)).find_map(|i| {
        let (avant, point, apres, suite) = (c[i - 1].1, c[i].1, c[i + 1].1, c[i + 2].1);
        (point == '.'
            && (avant.is_lowercase() || avant == ')')
            && apres.is_uppercase()
            && suite.is_lowercase())
        .then_some(c[i + 1].0)
    })
}

fn mots(ligne: &str) -> Vec<Mot<'_>> {
    let mut brut = Vec::new();
    for m in mots_bruts(ligne) {
        match point_colle(m.texte) {
            Some(k) => {
                brut.push(Mot { debut: m.debut, texte: &m.texte[..k] });
                brut.push(Mot { debut: m.debut + k, texte: &m.texte[k..] });
            }
            None => brut.push(m),
        }
    }
    brut
}

fn mots_bruts(ligne: &str) -> Vec<Mot<'_>> {
    let mut sortie = Vec::new();
    let mut debut = None;
    for (i, c) in ligne.char_indices() {
        match (c.is_whitespace(), debut) {
            (true, Some(d)) => {
                sortie.push(Mot { debut: d, texte: &ligne[d..i] });
                debut = None;
            }
            (false, None) => debut = Some(i),
            _ => {}
        }
    }
    if let Some(d) = debut {
        sortie.push(Mot { debut: d, texte: &ligne[d..] });
    }
    sortie
}

fn commence_majuscule(mot: &str) -> bool {
    mot.chars().next().is_some_and(char::is_uppercase)
}

/// Mot « Capitalisé » : une majuscule puis des minuscules (« Construire », « La »), pas un sigle.
fn capitalise(mot: &str) -> bool {
    let mut c = mot.chars();
    c.next().is_some_and(char::is_uppercase)
        && mot.chars().count() >= 2
        && c.all(|x| x.is_lowercase() || x == '\'' || x == '’' || x == '-')
}

fn termine_minuscule(mot: &str) -> bool {
    mot.chars().last().is_some_and(char::is_lowercase)
}

fn sans_ponctuation(mot: &str) -> bool {
    !mot.chars().any(|c| ",.;!?()[]".contains(c))
}

fn est_terme(mot: &str) -> bool {
    let p = plier(mot);
    VOCABULAIRE.iter().any(|t| t.present_dans(&p))
}

fn est_puce(mot: &str) -> bool {
    PUCES.contains(&mot) || mot.starts_with(['•', '●', '▪'])
}

/// Puce collée à la fin du mot précédent (« RDS.· Langage », « PHP· Notions ») : texte Indeed aplati.
fn puce_en_fin(avant: &str) -> bool {
    avant.chars().count() > 1 && avant.ends_with(['·', '•', '●', '▪'])
}

/// Fin de phrase : « donnée. Reste », « mission ; vous ».
fn fin_de_phrase(avant: &str, mot: &str) -> bool {
    let avant = avant.trim_end_matches(['"', '»', '”', ')', '\'']);
    avant.ends_with(';') || (avant.ends_with(['.', '!', '?']) && commence_majuscule(mot))
}

/// Index du premier mot d'un libellé qui se termine au mot `k` (suivi de « : »), s'il y en a un.
fn debut_libelle(m: &[Mot<'_>], k: usize) -> Option<usize> {
    let bas = k.saturating_sub(MOTS_LIBELLE - 1);
    (bas..=k)
        .rev()
        .take_while(|&j| sans_ponctuation(m[j].texte.trim_end_matches(':')))
        .find(|&j| commence_majuscule(m[j].texte))
}

/// Indices des mots où commence un libellé « Libellé : » (deux-points isolé ou collé).
fn libelles(m: &[Mot<'_>]) -> Vec<usize> {
    let mut sortie = Vec::new();
    for k in 0..m.len() {
        let colle = m[k].texte.ends_with(':') && m[k].texte.len() > 1;
        let isole = m.get(k + 1).is_some_and(|s| s.texte == ":");
        if colle || isole {
            if let Some(j) = debut_libelle(m, k) {
                sortie.push(j);
            }
        }
    }
    sortie
}

/// Majuscule collée à la puce précédente (texte aplati) : « … maintenables Prendre part … »,
/// « Docker, Kubernetes, SonarQube Expérience recherchée ».
fn puce_collee(m: &[Mot<'_>], i: usize) -> bool {
    let (Some(avant), Some(mot)) = (i.checked_sub(1).map(|j| m[j].texte), m.get(i).map(|x| x.texte)) else {
        return false;
    };
    if !capitalise(mot) || est_terme(mot) {
        return false;
    }
    let outil = MOTS_OUTILS.contains(&plier(avant).as_str());
    let apres_minuscule = !commence_majuscule(avant) && termine_minuscule(avant) && !outil;
    // Fin d'une énumération : « A, B, C Suite » (le dernier élément n'a pas de virgule).
    let fin_liste = i >= 2 && m[i - 2].texte.ends_with(',') && sans_ponctuation(avant) && !outil;
    apres_minuscule || fin_liste
}

/// Découpe une ligne en segments.
fn decouper_ligne<'a>(ligne: &'a str, index: usize, sortie: &mut Vec<Segment<'a>>) {
    let m = mots(ligne);
    let aplatie = ligne.chars().count() > LIGNE_APLATIE;
    let debuts_libelles = libelles(&m);
    let mut coupures: Vec<(usize, bool)> = vec![(0, debuts_libelles.contains(&0))];
    for i in 1..m.len() {
        let libelle = debuts_libelles.contains(&i);
        let coupe = libelle
            || est_puce(m[i].texte)
            || puce_en_fin(m[i - 1].texte)
            || fin_de_phrase(m[i - 1].texte, m[i].texte)
            || (aplatie && puce_collee(&m, i));
        if coupe {
            coupures.push((i, libelle));
        }
    }
    for (n, &(i, libelle)) in coupures.iter().enumerate() {
        let fin = coupures.get(n + 1).map_or(ligne.len(), |&(j, _)| m[j].debut);
        let debut = m.get(i).map_or(ligne.len(), |x| x.debut);
        let texte = nettoyer(&ligne[debut..fin]).trim_end_matches(['·', '•', '●', '▪']).trim_end();
        if texte.chars().any(char::is_alphanumeric) {
            sortie.push(Segment { texte, libelle, ligne: index });
        }
    }
}

/// Retire puces et symboles de tête, espaces de fin ; garde le texte exact.
#[must_use]
pub fn nettoyer(texte: &str) -> &str {
    texte
        .trim()
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .trim_end()
}

/// Découpe le texte entier en segments, ligne par ligne.
#[must_use]
pub fn decouper(texte: &str) -> Vec<Segment<'_>> {
    let mut sortie = Vec::new();
    for (index, ligne) in texte.lines().enumerate() {
        decouper_ligne(ligne, index, &mut sortie);
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    fn textes(t: &str) -> Vec<&str> {
        decouper(t).into_iter().map(|s| s.texte).collect()
    }

    #[test]
    fn phrases_et_lignes() {
        assert_eq!(
            textes("Python est partout. Reste à bien l'écrire.\n• Docker apprécié ; Kubernetes un plus"),
            vec!["Python est partout.", "Reste à bien l'écrire.", "Docker apprécié ;", "Kubernetes un plus"]
        );
    }

    #[test]
    fn version_et_sigle_ne_coupent_pas() {
        assert_eq!(textes("Langage : Python 3.10+, typage"), vec!["Langage : Python 3.10+, typage"]);
    }

    #[test]
    fn libelles_d_une_stack_aplatie() {
        let t = "La stack Langage : Python 3.10+, typage et tests (pytest) Frameworks : FastAPI, Django ou \
                 Flask selon les projets CI/CD et qualité : GitLab CI ou GitHub Actions, Docker";
        let s = decouper(t);
        assert_eq!(s[1].texte, "Langage : Python 3.10+, typage et tests (pytest)");
        assert!(s[1].libelle);
        assert_eq!(s[2].texte, "Frameworks : FastAPI, Django ou Flask selon les projets");
        assert_eq!(s[3].texte, "CI/CD et qualité : GitLab CI ou GitHub Actions, Docker");
    }

    #[test]
    fn puces_collees_dans_un_texte_aplati() {
        let t = "Concevoir des API et des services back-end en Python pour nos clients grands comptes \
                 Construire des traitements robustes, testés et maintenables Prendre part aux choix \
                 d'architecture Outils : Docker, Kubernetes, SonarQube Expérience recherchée 3 ans";
        let s = textes(t);
        assert_eq!(s[0], "Concevoir des API et des services back-end en Python pour nos clients grands comptes");
        assert_eq!(s[1], "Construire des traitements robustes, testés et maintenables");
        assert_eq!(s[3], "Outils : Docker, Kubernetes, SonarQube");
        assert_eq!(s[4], "Expérience recherchée 3 ans");
    }

    #[test]
    fn puces_collees_au_mot_precedent() {
        assert_eq!(
            textes("Administration en environnement RDS.· Langage de script (bash, Python).· Développement WEB PHP· Notions"),
            vec!["Administration en environnement RDS.", "Langage de script (bash, Python).", "Développement WEB PHP", "Notions"]
        );
    }

    #[test]
    fn point_colle_coupe_la_phrase() {
        assert_eq!(
            textes("Notions de PyTorch (lu).Compétences attendues en SQL"),
            vec!["Notions de PyTorch (lu).", "Compétences attendues en SQL"]
        );
        assert_eq!(textes("Python 3.10 et Node.js chez Acme"), vec!["Python 3.10 et Node.js chez Acme"]);
    }

    #[test]
    fn ecriture_inclusive_non_coupee() {
        assert_eq!(textes("On cherche un·e développeur·se Python"), vec!["On cherche un·e développeur·se Python"]);
    }

    #[test]
    fn ligne_courte_jamais_coupee_sur_majuscule() {
        assert_eq!(textes("Développeur Python Confirmé"), vec!["Développeur Python Confirmé"]);
    }
}
