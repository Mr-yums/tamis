//! Phrases de la collecte : bilan affiché dans l'historique et ligne du journal.

use super::{compter, Nom, Phrase};
use crate::acteur::Acteur;

const OFFRE: Nom = Nom::f("offre", "offres");
const NOUVELLE: Nom = Nom::f("nouvelle", "nouvelles");
const RETENUE: Nom = Nom::f("retenue", "retenues");

/// Chiffres d'une collecte terminée, prêts à formuler.
#[derive(Debug, Clone, Default)]
pub struct FaitCollecte<'a> {
    /// Intitulé de la recherche sans le nombre visé (« data · Lyon »), vide = toute la démo.
    pub intitule: String,
    /// Source en mots courts (« démo », « recherche web », « Bright Data · Glassdoor »).
    pub origine: &'a str,
    /// Enregistrements livrés par la source.
    pub livrees: u64,
    /// Résultats de recherche qui n'étaient pas des annonces (listes, annuaires).
    pub hors_annonces: u64,
    /// Annonces closes (expirées, pourvues).
    pub closes: u64,
    /// Offres gardées situées ailleurs que le lieu recherché.
    pub hors_lieu: u64,
    /// Offres retenues (lisibles et dans la recherche).
    pub retenues: u64,
    /// Offres jamais vues auparavant.
    pub nouvelles: u64,
    /// Offres écartées par les critères (démo filtrée ou contrat filtré après coup).
    pub ecartees: u64,
    /// Heure (HH:MM) de la même recherche déjà lancée aujourd'hui.
    pub deja_a: Option<&'a str>,
    /// Problèmes rencontrés ; non vide = échec.
    pub erreurs: &'a [String],
}

impl FaitCollecte<'_> {
    fn cible(&self) -> String {
        if self.intitule.is_empty() {
            String::new()
        } else {
            format!(" « {} »", self.intitule)
        }
    }

    fn origine(&self) -> String {
        match self.deja_a {
            Some(h) => format!("{}, même recherche qu'à {h}", self.origine),
            None => self.origine.to_string(),
        }
    }

    /// « 4 résultats sans annonce (listes ou annuaires) ignorés, 1 annonce close ignorée. » ou vide.
    fn signalements(&self) -> String {
        let mut s = Vec::new();
        if self.hors_annonces > 0 {
            s.push(format!(
                "{} (listes ou annuaires)",
                compter(
                    self.hors_annonces,
                    Nom::m("résultat sans annonce ignoré", "résultats sans annonce ignorés")
                )
            ));
        }
        if self.closes > 0 {
            s.push(compter(
                self.closes,
                Nom::f("annonce close ignorée", "annonces closes ignorées"),
            ));
        }
        if self.hors_lieu > 0 {
            s.push(compter(
                self.hors_lieu,
                Nom::f(
                    "annonce située ailleurs que le lieu recherché (gardée, lieu sur la carte)",
                    "annonces situées ailleurs que le lieu recherché (gardées, lieu sur la carte)",
                ),
            ));
        }
        if s.is_empty() {
            String::new()
        } else {
            format!(" {}.", majuscule(&s.join(", ")))
        }
    }
}

/// Bilan en une phrase, pour l'historique des collectes.
#[must_use]
pub fn bilan_collecte(f: &FaitCollecte<'_>) -> String {
    if f.retenues == 0 && f.ecartees > 0 {
        return format!(
            "Tous les résultats ont été écartés par les critères de la recherche.{}",
            f.signalements()
        );
    }
    if f.retenues == 0 {
        return format!(
            "Aucune offre pour cette recherche ; cela ne veut pas dire qu'aucune offre n'existe. \
             Aucun nouvel essai automatique.{}",
            f.signalements()
        );
    }
    let b = format!(
        "{}, {}.{}",
        compter(f.retenues, RETENUE),
        compter(f.nouvelles, NOUVELLE),
        f.signalements()
    );
    majuscule(&b)
}

fn majuscule(texte: &str) -> String {
    let mut c = texte.chars();
    c.next()
        .map_or_else(String::new, |p| p.to_uppercase().collect::<String>() + c.as_str())
}

/// Ligne du journal : « Tamis a collecté 20 offres « data · Lyon » (démo) : 3 retenues, aucune nouvelle. »
#[must_use]
pub fn phrase_collecte(f: &FaitCollecte<'_>) -> Phrase {
    let tamis = Acteur::Systeme;
    if !f.erreurs.is_empty() {
        return Phrase::new(
            &tamis,
            &format!(
                "n'a pas pu collecter{} ({}) : {}",
                f.cible(),
                f.origine(),
                f.erreurs.join(" ; ")
            ),
        );
    }
    if f.livrees == 0 {
        return Phrase::new(
            &tamis,
            &format!("n'a trouvé aucune offre{} ({})", f.cible(), f.origine()),
        );
    }
    let verbe = if f.deja_a.is_some() {
        "de nouveau collecté"
    } else {
        "collecté"
    };
    let suite = if f.retenues == 0 {
        "aucune ne correspond à la recherche".to_string()
    } else {
        format!(
            "{}, {}",
            compter(f.retenues, RETENUE),
            compter(f.nouvelles, NOUVELLE)
        )
    };
    Phrase::passe(
        &tamis,
        &format!(
            "{verbe} {}{} ({}) : {suite}",
            compter(f.livrees, OFFRE),
            f.cible(),
            f.origine()
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collecte_en_francais() {
        let mut f = FaitCollecte {
            intitule: "data · Lyon".into(),
            origine: "démo",
            livrees: 20,
            retenues: 3,
            ..FaitCollecte::default()
        };
        assert_eq!(
            phrase_collecte(&f).texte(),
            "Tamis a collecté 20 offres « data · Lyon » (démo) : 3 retenues, aucune nouvelle."
        );
        assert_eq!(bilan_collecte(&f), "3 retenues, aucune nouvelle.");
        f.deja_a = Some("18:05");
        f.nouvelles = 1;
        assert_eq!(
            phrase_collecte(&f).texte(),
            "Tamis a de nouveau collecté 20 offres « data · Lyon » (démo, même recherche qu'à 18:05) : \
             3 retenues, 1 nouvelle."
        );
        f.retenues = 0;
        assert!(bilan_collecte(&f).starts_with("Aucune offre"));
        f.ecartees = 17;
        assert!(bilan_collecte(&f).contains("écartés"));
        f.ecartees = 0;
        f.hors_annonces = 4;
        f.closes = 1;
        assert!(bilan_collecte(&f).ends_with(
            "Aucun nouvel essai automatique. 4 résultats sans annonce ignorés (listes ou annuaires), \
             1 annonce close ignorée."
        ));
        f.retenues = 2;
        f.hors_annonces = 0;
        f.closes = 0;
        f.hors_lieu = 1;
        assert!(bilan_collecte(&f).ends_with(
            "1 annonce située ailleurs que le lieu recherché (gardée, lieu sur la carte)."
        ));
    }
}
