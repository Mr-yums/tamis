//! Quantités accordées : « aucune alerte », « 1 alerte », « 2 alertes ». Jamais de « (s) ».

/// Un nom (ou un adjectif employé seul) avec son pluriel et son genre.
#[derive(Debug, Clone, Copy)]
pub struct Nom {
    /// Forme au singulier : « alerte ».
    pub singulier: &'static str,
    /// Forme au pluriel : « alertes ».
    pub pluriel: &'static str,
    /// Féminin : « aucune » plutôt qu'« aucun ».
    pub feminin: bool,
}

impl Nom {
    /// Nom féminin au pluriel régulier (+ s).
    #[must_use]
    pub const fn f(singulier: &'static str, pluriel: &'static str) -> Self {
        Self {
            singulier,
            pluriel,
            feminin: true,
        }
    }

    /// Nom masculin.
    #[must_use]
    pub const fn m(singulier: &'static str, pluriel: &'static str) -> Self {
        Self {
            singulier,
            pluriel,
            feminin: false,
        }
    }
}

/// « aucune alerte », « 1 alerte », « 2 alertes », « 1 250 offres ».
#[must_use]
pub fn compter(n: u64, nom: Nom) -> String {
    match n {
        0 if nom.feminin => format!("aucune {}", nom.singulier),
        0 => format!("aucun {}", nom.singulier),
        1 => format!("1 {}", nom.singulier),
        _ => format!("{} {}", milliers(n), nom.pluriel),
    }
}

/// 1250 → « 1 250 » (espace fine insécable, comme dans l'interface).
fn milliers(n: u64) -> String {
    let chiffres = n.to_string();
    let mut sortie = String::new();
    for (i, c) in chiffres.chars().enumerate() {
        if i > 0 && (chiffres.len() - i).is_multiple_of(3) {
            sortie.push('\u{202f}');
        }
        sortie.push(c);
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALERTE: Nom = Nom::f("alerte", "alertes");
    const BROUILLON: Nom = Nom::m("brouillon", "brouillons");

    #[test]
    fn accorde_zero_un_plusieurs() {
        assert_eq!(compter(0, ALERTE), "aucune alerte");
        assert_eq!(compter(0, BROUILLON), "aucun brouillon");
        assert_eq!(compter(1, ALERTE), "1 alerte");
        assert_eq!(compter(2, ALERTE), "2 alertes");
        assert_eq!(compter(1250, ALERTE), "1\u{202f}250 alertes");
    }
}
