//! Jeu « Linkedin job listings information » (gd_lpfll7v5hcqtkxl6l), offres PUBLIQUES collectées par
//! Bright Data : aucun compte LinkedIn de l'utilisateur n'est utilisé.
//!
//! Entrée « discover_by=keyword » (doc : `https://docs.brightdata.com/api-reference/scrapers/social-media-apis/linkedin-jobs-discover-by-keyword`) :
//! `location` obligatoire, `keyword`, `country`. Depuis novembre 2026, `job_type`, `experience_level`
//! et `remote` ne filtrent plus (doc) : non envoyés. `time_range` : valeurs non listées, non envoyé.
//! Champs lus : `job_posting_id`, `job_title`, `company_name`, `job_location`, `job_summary` (sinon
//! `job_description_formatted` sans HTML), `url`, `apply_link`, `job_base_pay_range`,
//! `application_availability` (faux = candidatures fermées).

use serde_json::{json, Value};
use tamis_domaine::lien::lien_web;
use tamis_domaine::requete::{lieu_ou_pays, mots_cles_jeu};
use tamis_domaine::{OffreBrute, Recherche};

use super::{erreur_fournisseur, identifiant, sans_html, texte, JeuDonnees};

/// Jeu LinkedIn Jobs.
#[derive(Debug, Clone, Copy, Default)]
pub struct Linkedin;

impl JeuDonnees for Linkedin {
    fn libelle(&self) -> &'static str {
        "LinkedIn Jobs"
    }

    fn source(&self) -> &'static str {
        "linkedin"
    }

    fn entree(&self, r: &Recherche) -> Value {
        json!({"location": lieu_ou_pays(r), "keyword": mots_cles_jeu(r), "country": r.pays})
    }

    fn offre(&self, v: &Value) -> Result<OffreBrute, String> {
        erreur_fournisseur(v)?;
        let url = lien_web(&texte(v, "url"));
        let id_source = identifiant(texte(v, "job_posting_id"), &url)?;
        let mut corps = texte(v, "job_summary");
        if corps.is_empty() {
            corps = sans_html(&texte(v, "job_description_formatted"));
        }
        let lien = lien_web(&texte(v, "apply_link"));
        let salaire = texte(v, "job_base_pay_range");
        Ok(OffreBrute {
            id_source,
            source: self.source().into(),
            titre: texte(v, "job_title"),
            entreprise: texte(v, "company_name"),
            lieu: texte(v, "job_location"),
            texte: corps,
            url,
            lien_candidature: (!lien.is_empty()).then_some(lien),
            salaire: (!salaire.is_empty()).then_some(salaire),
        })
    }

    fn close(&self, v: &Value) -> bool {
        v.get("application_availability") == Some(&Value::Bool(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tamis_domaine::{Fraicheur, Mode};

    #[test]
    fn entree_et_lecture() {
        let r = Recherche {
            mots_cles: "data engineer".into(),
            lieu: String::new(),
            pays: "FR".into(),
            nombre: 5,
            fraicheur: Fraicheur::Toutes,
            contrats: vec![],
            mode: Mode::Freelance,
        };
        assert_eq!(
            Linkedin.entree(&r),
            json!({"location": "France", "keyword": "data engineer freelance", "country": "FR"})
        );
        let v = json!({"job_posting_id": "4012", "job_title": "Data Engineer", "company_name": "Ciril",
            "job_location": "Lyon", "job_summary": "", "job_description_formatted": "<p>Python</p>",
            "url": "https://fr.linkedin.com/jobs/view/4012", "application_availability": false});
        let o = Linkedin.offre(&v).expect("lisible");
        assert_eq!(o.id(), "linkedin-4012");
        assert_eq!(o.texte, "Python");
        assert!(Linkedin.close(&v));
    }
}
