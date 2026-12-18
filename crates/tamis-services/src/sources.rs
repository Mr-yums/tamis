//! Sources de collecte cochées dans Réglages et jeux de données Bright Data (Web Scraper API).
//!
//! Identifiants vérifiés le 14/12/2026 dans le catalogue officiel `https://docs.brightdata.com/scrapers.json`
//! (schéma par jeu : `https://docs.brightdata.com/scrapers/<id>.json`). Ils restent réglables : Bright
//! Data peut les changer. Coût publié (`https://docs.brightdata.com/general/account/billing-and-pricing/free-tier`) :
//! 1 crédit par enregistrement livré, pris sur les 5 000 crédits gratuits du mois.

use serde::{Deserialize, Serialize};

use crate::collecte::ChoixSource;

/// Jeu de données Bright Data (« Scraper API »).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum JeuBrightData {
    /// « Linkedin job listings information ».
    Linkedin,
    /// « Indeed job listings information ».
    Indeed,
    /// « Glassdoor job listings information ».
    Glassdoor,
}

impl JeuBrightData {
    /// Les trois jeux, dans l'ordre d'affichage.
    pub const TOUS: [JeuBrightData; 3] = [
        JeuBrightData::Linkedin,
        JeuBrightData::Indeed,
        JeuBrightData::Glassdoor,
    ];

    /// Identifiant publié dans le catalogue officiel.
    #[must_use]
    pub fn id_par_defaut(self) -> &'static str {
        match self {
            JeuBrightData::Linkedin => "gd_lpfll7v5hcqtkxl6l",
            JeuBrightData::Indeed => "gd_l4dx9j9sscpvs7no2",
            JeuBrightData::Glassdoor => "gd_lpfbbndm1xnopbrcr0",
        }
    }

    /// Libellé affiché.
    #[must_use]
    pub fn libelle(self) -> &'static str {
        match self {
            JeuBrightData::Linkedin => "LinkedIn Jobs",
            JeuBrightData::Indeed => "Indeed",
            JeuBrightData::Glassdoor => "Glassdoor",
        }
    }

    /// Choix de source correspondant.
    #[must_use]
    pub fn choix(self) -> ChoixSource {
        match self {
            JeuBrightData::Linkedin => ChoixSource::Linkedin,
            JeuBrightData::Indeed => ChoixSource::Indeed,
            JeuBrightData::Glassdoor => ChoixSource::Brightdata,
        }
    }

    /// Page de documentation officielle du jeu (entrées et champs).
    #[must_use]
    pub fn documentation(self) -> String {
        format!(
            "https://docs.brightdata.com/scrapers/{}.json",
            self.id_par_defaut()
        )
    }
}

/// Identifiant de jeu plausible : « gd_ » puis lettres minuscules et chiffres.
#[must_use]
pub fn format_id_jeu(id: &str) -> bool {
    id.strip_prefix("gd_").is_some_and(|reste| {
        (6..=40).contains(&reste.len())
            && reste
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

/// Sources cochées et identifiants des jeux.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReglagesSources {
    /// Sources cochées (proposées par défaut au moment de collecter). La démo n'en fait pas partie.
    pub actives: Vec<ChoixSource>,
    /// Identifiant LinkedIn Jobs.
    #[serde(default = "id_linkedin")]
    pub linkedin: String,
    /// Identifiant Indeed.
    #[serde(default = "id_indeed")]
    pub indeed: String,
    /// Identifiant Glassdoor.
    #[serde(default = "id_glassdoor")]
    pub glassdoor: String,
}

fn id_linkedin() -> String {
    JeuBrightData::Linkedin.id_par_defaut().into()
}
fn id_indeed() -> String {
    JeuBrightData::Indeed.id_par_defaut().into()
}
fn id_glassdoor() -> String {
    JeuBrightData::Glassdoor.id_par_defaut().into()
}

impl Default for ReglagesSources {
    fn default() -> Self {
        Self {
            actives: vec![ChoixSource::Web],
            linkedin: id_linkedin(),
            indeed: id_indeed(),
            glassdoor: id_glassdoor(),
        }
    }
}

impl ReglagesSources {
    /// Identifiant réglé pour un jeu.
    #[must_use]
    pub fn id(&self, jeu: JeuBrightData) -> &str {
        match jeu {
            JeuBrightData::Linkedin => &self.linkedin,
            JeuBrightData::Indeed => &self.indeed,
            JeuBrightData::Glassdoor => &self.glassdoor,
        }
    }

    /// Nettoie et valide (identifiants au bon format, pas de démo, pas de doublon).
    pub fn valider(mut self) -> Result<Self, String> {
        for (jeu, id) in [
            (JeuBrightData::Linkedin, &mut self.linkedin),
            (JeuBrightData::Indeed, &mut self.indeed),
            (JeuBrightData::Glassdoor, &mut self.glassdoor),
        ] {
            *id = id.trim().to_string();
            if id.is_empty() {
                *id = jeu.id_par_defaut().into();
            }
            if !format_id_jeu(id) {
                return Err(format!(
                    "identifiant {} invalide : « gd_ » suivi de lettres minuscules et de chiffres",
                    jeu.libelle()
                ));
            }
        }
        let mut actives = Vec::new();
        for s in self.actives {
            if s != ChoixSource::Demo && !actives.contains(&s) {
                actives.push(s);
            }
        }
        self.actives = actives;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiants_du_catalogue_au_bon_format() {
        for jeu in JeuBrightData::TOUS {
            assert!(format_id_jeu(jeu.id_par_defaut()), "{jeu:?}");
        }
        assert!(!format_id_jeu("gd_ABC"));
        assert!(!format_id_jeu("xx_lpfll7v5hcqtkxl6l"));
    }

    #[test]
    fn validation() {
        let r = ReglagesSources {
            actives: vec![
                ChoixSource::Web,
                ChoixSource::Demo,
                ChoixSource::Web,
                ChoixSource::Indeed,
            ],
            linkedin: " ".into(),
            ..ReglagesSources::default()
        }
        .valider()
        .expect("valide");
        assert_eq!(r.actives, vec![ChoixSource::Web, ChoixSource::Indeed]);
        assert_eq!(r.linkedin, "gd_lpfll7v5hcqtkxl6l");
        let mauvais = ReglagesSources {
            indeed: "n'importe quoi".into(),
            ..ReglagesSources::default()
        };
        assert!(mauvais.valider().is_err());
    }
}
