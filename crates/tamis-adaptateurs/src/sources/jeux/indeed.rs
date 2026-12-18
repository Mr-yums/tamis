//! Jeu « Indeed job listings information » (gd_l4dx9j9sscpvs7no2), offres PUBLIQUES collectées par
//! Bright Data : aucun compte Indeed de l'utilisateur n'est utilisé.
//!
//! Entrée « discover_by=keyword » (catalogue : `https://docs.brightdata.com/scrapers/gd_l4dx9j9sscpvs7no2.json`) :
//! `country`, `domain`, `keyword_search`, `location` obligatoires ; `date_posted`, `posted_by`, `pay`,
//! `location_radius` facultatifs (valeurs non documentées : non envoyés). Le format de `domain` n'est
//! pas documenté : Tamis envoie le site Indeed du pays (« fr.indeed.com »), à confirmer au premier
//! essai réel. Champs lus : `jobid`, `job_title`, `company_name`, `location`, `description_text`
//! (sinon `description`), `url`, `apply_link`, `salary_formatted`, `is_expired`.

use serde_json::{json, Value};
use tamis_domaine::lien::lien_web;
use tamis_domaine::requete::{lieu_ou_pays, mots_cles_jeu};
use tamis_domaine::{OffreBrute, Recherche};

use super::{erreur_fournisseur, identifiant, sans_html, texte, JeuDonnees};

/// Jeu Indeed.
#[derive(Debug, Clone, Copy, Default)]
pub struct Indeed;

/// Site Indeed d'un pays (« FR » → « fr.indeed.com », « US » → « www.indeed.com »).
#[must_use]
pub fn domaine(pays: &str) -> String {
    match pays.to_ascii_lowercase().as_str() {
        "us" | "" => "www.indeed.com".into(),
        cc => format!("{cc}.indeed.com"),
    }
}

impl JeuDonnees for Indeed {
    fn libelle(&self) -> &'static str {
        "Indeed"
    }

    fn source(&self) -> &'static str {
        "indeed"
    }

    fn entree(&self, r: &Recherche) -> Value {
        json!({
            "country": r.pays,
            "domain": domaine(&r.pays),
            "keyword_search": mots_cles_jeu(r),
            "location": lieu_ou_pays(r),
        })
    }

    fn offre(&self, v: &Value) -> Result<OffreBrute, String> {
        erreur_fournisseur(v)?;
        let url = lien_web(&texte(v, "url"));
        let id_source = identifiant(texte(v, "jobid"), &url)?;
        let mut corps = texte(v, "description_text");
        if corps.is_empty() {
            corps = sans_html(&texte(v, "description"));
        }
        let lien = lien_web(&texte(v, "apply_link"));
        let salaire = texte(v, "salary_formatted");
        Ok(OffreBrute {
            id_source,
            source: self.source().into(),
            titre: texte(v, "job_title"),
            entreprise: texte(v, "company_name"),
            lieu: texte(v, "location"),
            texte: corps,
            url,
            lien_candidature: (!lien.is_empty()).then_some(lien),
            salaire: (!salaire.is_empty()).then_some(salaire),
        })
    }

    fn close(&self, v: &Value) -> bool {
        v.get("is_expired") == Some(&Value::Bool(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domaine_du_pays() {
        assert_eq!(domaine("FR"), "fr.indeed.com");
        assert_eq!(domaine("US"), "www.indeed.com");
    }

    #[test]
    fn lecture() {
        let v = json!({"jobid": "abc", "job_title": "Data", "company_name": "E", "location": "Lyon",
            "description_text": "Python et SQL", "url": "https://fr.indeed.com/viewjob?jk=abc",
            "is_expired": true, "salary_formatted": "45 000 € par an"});
        let o = Indeed.offre(&v).expect("lisible");
        assert_eq!(o.id(), "indeed-abc");
        assert_eq!(o.salaire.as_deref(), Some("45 000 € par an"));
        assert!(Indeed.close(&v));
    }
}
