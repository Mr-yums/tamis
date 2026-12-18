//! Formulation des phrases du journal : un sujet (« Tu », « L'agent Claude », « Tamis »), séparé du
//! reste de la phrase, conjugué et accordé selon ce sujet. Aucune phrase n'est assemblée à la main
//! ailleurs : tout passe par [`Phrase::passe`] et [`compter`].

mod collecte;
mod quantite;

pub use collecte::{bilan_collecte, phrase_collecte, FaitCollecte};
pub use quantite::{compter, Nom};

use crate::acteur::Acteur;

/// Une phrase prête à afficher : le sujet d'un côté, le reste (verbe conjugué compris) de l'autre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phrase {
    /// Sujet, avec sa majuscule : « Tu », « L'agent Claude », « Tamis ».
    pub sujet: String,
    /// Reste de la phrase, verbe en tête, point final compris : « as enregistré ton compte Gmail. »
    pub reste: String,
}

impl Phrase {
    /// Passé composé avec l'auxiliaire avoir. `participe` commence par le participe passé et peut
    /// contenir les marques `{ton}`, `{ta}`, `{tes}` : « ton » pour toi, « le » pour un autre sujet.
    #[must_use]
    pub fn passe(acteur: &Acteur, participe: &str) -> Self {
        let auxiliaire = if *acteur == Acteur::Humain { "as" } else { "a" };
        Self::new(acteur, &format!("{auxiliaire} {}", possessifs(acteur, participe)))
    }

    /// Phrase dont le verbe est déjà conjugué pour ce sujet (cas rare, ex. « n'a rien trouvé »).
    #[must_use]
    pub fn new(acteur: &Acteur, reste: &str) -> Self {
        let mut reste = reste.split_whitespace().collect::<Vec<_>>().join(" ");
        if !reste.ends_with(['.', '!', '?']) {
            reste.push('.');
        }
        Self {
            sujet: sujet(acteur),
            reste,
        }
    }

    /// Phrase complète, une seule espace entre le sujet et le verbe.
    #[must_use]
    pub fn texte(&self) -> String {
        format!("{} {}", self.sujet, self.reste)
    }
}

/// Sujet d'une phrase pour cet acteur.
#[must_use]
pub fn sujet(acteur: &Acteur) -> String {
    match acteur {
        Acteur::Humain => "Tu".into(),
        Acteur::Agent(nom) => match crate::acteur::nom_agent(nom) {
            n if n.is_empty() => "L'agent IA".into(),
            n => format!("L'agent {n}"),
        },
        Acteur::Systeme => "Tamis".into(),
    }
}

fn possessifs(acteur: &Acteur, texte: &str) -> String {
    let toi = *acteur == Acteur::Humain;
    let (ton, ta, tes) = if toi {
        ("ton", "ta", "tes")
    } else {
        ("le", "la", "les")
    };
    texte
        .replace("{ton}", ton)
        .replace("{ta}", ta)
        .replace("{tes}", tes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conjugue_selon_le_sujet() {
        let p = Phrase::passe(
            &Acteur::Humain,
            "enregistré {ton} compte Gmail (mot de passe chiffré)",
        );
        assert_eq!(
            p.texte(),
            "Tu as enregistré ton compte Gmail (mot de passe chiffré)."
        );
        let p = Phrase::passe(&Acteur::Agent("Claude".into()), "enregistré {ton} compte Gmail");
        assert_eq!(p.texte(), "L'agent Claude a enregistré le compte Gmail.");
        let p = Phrase::passe(&Acteur::Systeme, "collecté  20 offres");
        assert_eq!(p.texte(), "Tamis a collecté 20 offres.");
    }
}
