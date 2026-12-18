//! Choix et coupe de l'extrait d'offre qui prouve une exigence : la phrase
//! ou la puce qui contient le terme, en préférant une phrase d'exigence (« Stack : Python 3.10+ ») à une
//! phrase d'accroche, centrée sur le terme et bornée aux limites de mots, avec « … » quand elle est coupée.

use crate::segments::Segment;
use crate::texte::plier;
use crate::vocabulaire::Terme;

/// Longueur maximale d'un extrait (caractères, hors « … »).
pub const EXTRAIT_MAX: usize = 170;

/// Marques d'une phrase d'exigence (texte plié).
const EXIGENCE: &[&str] = &[
    "maitris", "experience", "connaissance", "competence", "stack", "requis", "exige", "souhait",
    "apprecie", "vous avez", "tu as", "vous etes", "tu es", "langage", "environnement technique", "outils",
    "pratique", "solide", "bonus", "atout", "un plus", "idealement", "indispensable", "obligatoire",
    "required", "knowledge", "proficien", "diplome", "formation", "niveau",
];
/// Marques d'une phrase d'accroche (marketing), qui ne prouve pas une exigence.
const ACCROCHE: &[&str] = &[
    "est partout", "on aime", "nous aimons", "chez nous", "rejoins", "rejoindre", "rejoignez", "leader",
    "passion", "aventure", "nous sommes", "notre mission", "notre ambition", "qui sommes", "a propos",
    "about us", "we are", "fier", "pionnier", "en pleine croissance",
];

/// Extrait retenu pour une exigence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extrait {
    /// Texte exact de l'offre, éventuellement entouré de « … ».
    pub texte: String,
    /// Mot(s) exact(s) de l'offre qui ont déclenché l'exigence (à mettre en évidence).
    pub terme: String,
    /// Seule une phrase d'accroche cite le terme.
    pub accroche: bool,
}

fn contient(plie: &str, marques: &[&str]) -> bool {
    marques.iter().any(|m| plie.contains(m))
}

fn est_accroche(segment: &str) -> bool {
    contient(&plier(segment), ACCROCHE)
}

/// Note d'un segment candidat : plus haut = meilleure preuve d'exigence.
fn note(s: &Segment<'_>, ligne_profil: Option<usize>) -> i32 {
    let plie = plier(s.texte);
    let mut n = 0;
    if s.libelle {
        n += 3;
    }
    if contient(&plie, EXIGENCE) {
        n += 2;
    }
    if ligne_profil.is_some_and(|l| s.ligne >= l) {
        n += 1;
    }
    if contient(&plie, ACCROCHE) {
        n -= 4;
    }
    n
}

/// Positions (octets) des mots d'un texte.
fn bornes_mots(texte: &str) -> Vec<(usize, usize)> {
    let mut sortie = Vec::new();
    let mut debut = None;
    for (i, c) in texte.char_indices() {
        match (c.is_whitespace(), debut) {
            (true, Some(d)) => {
                sortie.push((d, i));
                debut = None;
            }
            (false, None) => debut = Some(i),
            _ => {}
        }
    }
    if let Some(d) = debut {
        sortie.push((d, texte.len()));
    }
    sortie
}

/// Mot qui est un lien (Markdown, URL) : un terme qui n'apparaît que là ne prouve rien.
fn est_lien(mot: &str) -> bool {
    ["](", "http", "://", "www.", ".html", ".htm", ".svg"].iter().any(|m| mot.contains(m))
}

/// Copie du texte où les liens sont remplacés par des espaces (mêmes positions en octets).
fn masquer_liens(texte: &str) -> String {
    let mut sortie = texte.to_string();
    for (d, f) in bornes_mots(texte) {
        if est_lien(&texte[d..f]) {
            sortie.replace_range(d..f, &" ".repeat(f - d));
        }
    }
    sortie
}

/// Plus petite suite de mots qui contient le terme : (premier mot, dernier mot).
fn mots_du_terme(texte: &str, mots: &[(usize, usize)], terme: &Terme) -> Option<(usize, usize)> {
    let premier = mots.first()?.0;
    let fin = (0..mots.len()).find(|&k| terme.present_dans(&plier(&texte[premier..mots[k].1])))?;
    let debut = (0..=fin)
        .rev()
        .find(|&i| terme.present_dans(&plier(&texte[mots[i].0..mots[fin].1])))?;
    Some((debut, fin))
}

fn longueur(texte: &str) -> usize {
    texte.chars().count()
}

/// Élargit la fenêtre [debut, fin] mot par mot, du côté qui a le moins de contexte, sous la limite :
/// le terme reste au centre de l'extrait.
fn fenetre(texte: &str, mots: &[(usize, usize)], debut: usize, fin: usize) -> (usize, usize) {
    let (mut d, mut f) = (debut, fin);
    let taille = |d: usize, f: usize| longueur(&texte[mots[d].0..mots[f].1]);
    loop {
        let gauche = d > 0 && taille(d - 1, f) <= EXTRAIT_MAX;
        let droite = f + 1 < mots.len() && taille(d, f + 1) <= EXTRAIT_MAX;
        let contexte_gauche = longueur(&texte[mots[d].0..mots[debut].0]);
        let contexte_droit = longueur(&texte[mots[fin].1..mots[f].1]);
        match (gauche, droite) {
            (false, false) => return (d, f),
            (true, true) if contexte_gauche <= contexte_droit => d -= 1,
            (true, true) | (false, true) => f += 1,
            (true, false) => d -= 1,
        }
    }
}

/// Coupe le segment autour du terme ; renvoie (extrait, terme exact).
fn couper_autour(texte: &str, terme: &Terme) -> Option<(String, String)> {
    let mots = bornes_mots(texte);
    let (d, f) = mots_du_terme(&masquer_liens(texte), &mots, terme)?;
    let exact = texte[mots[d].0..mots[f].1]
        .trim_matches(|c: char| !(c.is_alphanumeric() || c == '+' || c == '#'))
        .to_string();
    if longueur(texte) <= EXTRAIT_MAX {
        return Some((texte.to_string(), exact));
    }
    let (d, f) = fenetre(texte, &mots, d, f);
    let coeur = texte[mots[d].0..mots[f].1].trim_end_matches([',', ';', ':']);
    let avant = if d > 0 { "… " } else { "" };
    let apres = if f + 1 < mots.len() { " …" } else { "" };
    Some((format!("{avant}{coeur}{apres}"), exact))
}

/// Choisit le meilleur segment qui cite le terme et en tire l'extrait.
#[must_use]
pub fn extraire(segments: &[Segment<'_>], terme: &Terme, ligne_profil: Option<usize>) -> Option<Extrait> {
    let meilleur = segments
        .iter()
        .enumerate()
        .filter(|(_, s)| terme.present_dans(&plier(&masquer_liens(s.texte))))
        // Meilleure note, puis segment le plus court, puis le premier.
        .max_by_key(|(i, s)| (note(s, ligne_profil), std::cmp::Reverse(longueur(s.texte)), std::cmp::Reverse(*i)))
        .map(|(_, s)| s)?;
    let (texte, exact) = couper_autour(meilleur.texte, terme)?;
    Some(Extrait {
        texte,
        terme: exact,
        accroche: est_accroche(meilleur.texte),
    })
}
