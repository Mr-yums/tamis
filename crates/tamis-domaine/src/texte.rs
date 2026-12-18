//! Outils de texte : normalisation typographique, pliage des accents et
//! vérification qu'une citation est réellement copiée d'un texte source (jamais paraphrasée).

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// Longueur minimale d'un fragment de citation : en dessous, « citer » ne prouve rien.
pub const FRAGMENT_MIN: usize = 4;

fn typographie(c: char) -> char {
    match c {
        '\u{2019}' | '\u{2018}' | '\u{02BC}' | '\u{00B4}' | '`' => '\'',
        '\u{00AB}' | '\u{00BB}' | '\u{201C}' | '\u{201D}' | '\u{201E}' => '"',
        '\u{2013}' | '\u{2014}' | '\u{2011}' | '\u{2212}' => '-',
        '\u{00A0}' | '\u{202F}' | '\u{2009}' | '\u{2022}' | '\u{00B7}' | '\u{25CF}' => ' ',
        autre => autre,
    }
}

/// Normalisation typographique seulement (espaces, apostrophes, tirets, casse) : les mots et leur ordre
/// restent ceux de la source.
#[must_use]
pub fn normaliser(texte: &str) -> String {
    let plie: String = texte.nfkc().map(typographie).collect::<String>().to_lowercase();
    plie.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Normalise puis retire les accents : sert à la recherche de mots-clés, jamais à la vérification des
/// citations.
#[must_use]
pub fn plier(texte: &str) -> String {
    normaliser(texte)
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect::<String>()
        .replace('œ', "oe")
        .replace('æ', "ae")
}

/// Nombre lisible à la française : espace fine insécable entre les milliers (« 5 000 »).
#[must_use]
pub fn milliers(n: u64) -> String {
    let chiffres = n.to_string();
    let mut sortie = String::new();
    for (i, c) in chiffres.chars().enumerate() {
        if i > 0 && (chiffres.len() - i).is_multiple_of(3) {
            sortie.push('\u{202F}');
        }
        sortie.push(c);
    }
    sortie
}

/// Découpe une citation en fragments : points de suspension, retours à la ligne, guillemets et
/// points-virgules séparent des passages distincts copiés de la source.
fn fragments(citation: &str) -> Vec<String> {
    let brut: String = citation.nfkc().collect();
    brut.replace("[...]", "\n")
        .replace("...", "\n")
        .split(['…', '\n', '«', '»', '“', '”', ';'])
        .map(|p| {
            normaliser(p)
                .trim_matches(|c: char| " \"'.,;:()[]-".contains(c))
                .to_string()
        })
        .filter(|f| !f.is_empty())
        .collect()
}

/// Vrai quand chaque fragment de la citation figure mot pour mot dans la source (après normalisation
/// typographique) et que la citation n'est pas triviale.
#[must_use]
pub fn est_cite(citation: &str, source: &str) -> bool {
    let morceaux = fragments(citation);
    if morceaux.is_empty() || morceaux.iter().any(|f| f.chars().count() < FRAGMENT_MIN) {
        return false;
    }
    let source = normaliser(source);
    morceaux.iter().all(|f| source.contains(f.as_str()))
}

/// Coupe un texte à `max` caractères sans casser un caractère multi-octet.
#[must_use]
pub fn couper(texte: &str, max: usize) -> String {
    texte.chars().take(max).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalise_apostrophes_et_espaces() {
        assert_eq!(normaliser("L’équipe   «data»"), "l'équipe \"data\"");
    }

    #[test]
    fn plie_les_accents() {
        assert_eq!(
            plier("Ingénieur Électronique œuvre"),
            "ingenieur electronique oeuvre"
        );
    }

    #[test]
    fn citation_exacte_acceptee() {
        let source = "Vous maîtrisez Python et SQL.\nVous aimez l’équipe.";
        assert!(est_cite("vous maîtrisez Python", source));
        assert!(est_cite("Vous maîtrisez Python … vous aimez l'équipe", source));
    }

    /// GARDE — ne pas supprimer : protège la porte des citations. Voir AGENTS.md.
    #[test]
    fn garde_paraphrase_refusee() {
        assert!(!est_cite(
            "Vous connaissez Python",
            "Vous maîtrisez Python et SQL."
        ));
    }

    #[test]
    fn citation_triviale_refusee() {
        assert!(!est_cite("et", "Python et SQL"));
        assert!(!est_cite("", "Python et SQL"));
    }
}

#[cfg(test)]
mod milliers_tests {
    #[test]
    fn milliers_a_la_francaise() {
        assert_eq!(super::milliers(5000), "5\u{202F}000");
        assert_eq!(super::milliers(999), "999");
        assert_eq!(super::milliers(1_234_567), "1\u{202F}234\u{202F}567");
    }
}
