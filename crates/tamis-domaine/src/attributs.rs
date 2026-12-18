//! Attributs d'une offre servant aux filtres du tableau : contrats et mode (emploi / freelance) lus
//! dans le texte, télétravail. Ce qui n'est pas écrit dans l'offre reste « non précisé », jamais deviné.

use regex::Regex;
use serde::Serialize;

use crate::mode::Mode;
use crate::offre::OffreBrute;
use crate::recherche::{detecter_contrats, Contrat};
use crate::texte::plier;

/// Télétravail annoncé par l'offre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Teletravail {
    /// Entièrement à distance.
    Complet,
    /// Une partie de la semaine.
    Hybride,
    /// Sur site, sans télétravail mentionné.
    SurSite,
    /// L'offre n'en dit rien.
    NonPrecise,
}

/// Attributs de filtre d'une offre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Attributs {
    /// Contrats mentionnés.
    pub contrats: Vec<Contrat>,
    /// Modes compatibles (vide = contrat non précisé).
    pub modes: Vec<Mode>,
    /// Télétravail.
    pub teletravail: Teletravail,
}

const COMPLET: &str = r"100 ?% (?:en )?(?:tele ?travail|remote|a distance)|full[- ]remote|fully remote|entierement (?:en tele ?travail|a distance)|teletravail (?:complet|total|integral)";
const HYBRIDE: &str = r"hybride|hybrid|tele ?travail (?:partiel|possible|occasionnel)|\d ?(?:jours?|j) (?:de |en )?tele ?travail|tele ?travail \d|jours? de remote|remote partiel|partial remote";
const SUR_SITE: &str = r"sur site|en presentiel|100 ?% presentiel|on[- ]site|pas de tele ?travail";

fn trouve(motif: &str, texte: &str) -> bool {
    Regex::new(motif).is_ok_and(|r| r.is_match(texte))
}

/// Télétravail lu dans le titre, le lieu et le texte.
#[must_use]
pub fn teletravail(texte: &str) -> Teletravail {
    let t = plier(texte).replace('-', " ");
    if trouve(COMPLET, &t) {
        Teletravail::Complet
    } else if trouve(HYBRIDE, &t) {
        Teletravail::Hybride
    } else if trouve(SUR_SITE, &t) {
        Teletravail::SurSite
    } else if trouve(r"tele ?travail|remote", &t) {
        Teletravail::Hybride
    } else {
        Teletravail::NonPrecise
    }
}

/// Attributs d'une offre.
#[must_use]
pub fn attributs(o: &OffreBrute) -> Attributs {
    // Sans les lignes de menu ni les « offres similaires » : un menu « Télétravail » ou « Alternance »
    // du site n'est pas une information de l'annonce.
    let tout = format!("{}\n{}\n{}", o.titre, o.lieu, crate::page::nettoyer_page(&o.texte));
    let contrats = detecter_contrats(&tout);
    let mut modes = Vec::new();
    if contrats.iter().any(|c| *c != Contrat::Freelance) {
        modes.push(Mode::Emploi);
    }
    if contrats.contains(&Contrat::Freelance) || trouve(r"\bmission freelance\b|\btjm\b", &plier(&tout)) {
        modes.push(Mode::Freelance);
    }
    Attributs {
        contrats,
        modes,
        teletravail: teletravail(&tout),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offre(texte: &str) -> OffreBrute {
        OffreBrute {
            id_source: "1".into(),
            source: "web".into(),
            titre: "Développeur".into(),
            entreprise: "X".into(),
            lieu: "Lyon".into(),
            texte: texte.into(),
            url: String::new(),
            lien_candidature: None,
            salaire: None,
        }
    }

    #[test]
    fn teletravail_lu() {
        assert_eq!(teletravail("Poste 100 % télétravail"), Teletravail::Complet);
        assert_eq!(
            teletravail("2 jours de télétravail par semaine"),
            Teletravail::Hybride
        );
        assert_eq!(teletravail("Travail sur site à Lyon"), Teletravail::SurSite);
        assert_eq!(teletravail("Rien sur le sujet"), Teletravail::NonPrecise);
    }

    #[test]
    fn menus_du_site_ignores() {
        let o = offre("[Télétravail hybride (2 jours semaine)](/app/fr/emploi-teletravail)\n*   [Alternance](/alternance)\nPoste en CDI à Lille.");
        let a = attributs(&o);
        assert_eq!(a.teletravail, Teletravail::NonPrecise);
        assert_eq!(a.contrats, vec![Contrat::Cdi]);
    }

    #[test]
    fn modes_depuis_les_contrats() {
        assert_eq!(attributs(&offre("CDI à pourvoir")).modes, vec![Mode::Emploi]);
        assert_eq!(
            attributs(&offre("Mission freelance de 6 mois, TJM")).modes,
            vec![Mode::Freelance]
        );
        assert_eq!(
            attributs(&offre("CDI ou freelance")).modes,
            vec![Mode::Emploi, Mode::Freelance]
        );
        assert!(attributs(&offre("Rejoignez-nous")).modes.is_empty());
    }
}
