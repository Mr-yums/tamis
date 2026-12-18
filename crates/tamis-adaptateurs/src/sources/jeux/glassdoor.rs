//! Jeu « Glassdoor job listings information » (gd_lpfbbndm1xnopbrcr0). Entrée « discover_by=keyword » :
//! `keyword` et `location` obligatoires, `country`, `date_posted` (valeurs non documentées : non
//! envoyé). Le texte de l'offre est dans `job_overview` : s'il manque, l'offre garde un texte VIDE pour
//! être refusée visiblement par la collecte (jamais triée en silence).

use serde_json::{json, Value};
use tamis_domaine::lien::lien_web;
use tamis_domaine::requete::{lieu_ou_pays, mots_cles_jeu};
use tamis_domaine::{OffreBrute, Recherche};

use super::{erreur_fournisseur, identifiant, texte, JeuDonnees};

/// Nom de la source, enregistré dans l'identifiant des offres.
pub const SOURCE: &str = "glassdoor";

/// Jeu Glassdoor.
#[derive(Debug, Clone, Copy, Default)]
pub struct Glassdoor;

impl JeuDonnees for Glassdoor {
    fn libelle(&self) -> &'static str {
        "Glassdoor"
    }

    fn source(&self) -> &'static str {
        SOURCE
    }

    fn entree(&self, r: &Recherche) -> Value {
        json!({"keyword": mots_cles_jeu(r), "location": lieu_ou_pays(r), "country": r.pays})
    }

    fn offre(&self, v: &Value) -> Result<OffreBrute, String> {
        offre_depuis_json(v)
    }
}

/// « 42000 » → « 42 000 » (espace fine insécable), texte laissé tel quel s'il n'est pas un nombre.
fn milliers(nombre: &str) -> String {
    let n = nombre.trim();
    if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) {
        return n.to_string();
    }
    let chiffres: Vec<char> = n.chars().collect();
    let mut sortie = String::new();
    for (i, c) in chiffres.iter().enumerate() {
        if i > 0 && (chiffres.len() - i).is_multiple_of(3) {
            sortie.push('\u{202F}');
        }
        sortie.push(*c);
    }
    sortie
}

/// « 30000 - 42000 » → « 30 000 – 42 000 » ; « 3000 - 3000 » → « 3 000 ».
fn fourchette_lisible(brut: &str) -> String {
    match brut.split_once(" - ") {
        Some((a, b)) if a.trim() == b.trim() => milliers(a),
        Some((a, b)) => format!("{} – {}", milliers(a), milliers(b)),
        None => milliers(brut),
    }
}

fn salaire(v: &Value) -> Option<String> {
    let fourchette = texte(v, "pay_range_Employer_est");
    if fourchette.is_empty() {
        return None;
    }
    let fourchette = fourchette_lisible(&fourchette);
    let devise = match texte(v, "pay_range_currency").as_str() {
        "EUR" => "€".to_string(),
        "USD" => "$".to_string(),
        autre => autre.to_string(),
    };
    let periode = match texte(v, "pay_type").as_str() {
        "ANNUAL" => " / an",
        "MONTHLY" => " / mois",
        "HOURLY" => " / heure",
        _ => "",
    };
    Some(
        format!("{fourchette} {devise}{periode} (estimation employeur)")
            .trim()
            .to_string(),
    )
}

/// Convertit un enregistrement en offre brute ; `Err` si ce n'est pas une offre (erreur de collecte).
pub fn offre_depuis_json(v: &Value) -> Result<OffreBrute, String> {
    erreur_fournisseur(v)?;
    let url = lien_web(&texte(v, "url"));
    let id_source = identifiant(texte(v, "job_posting_id"), &url)?;
    let lien = lien_web(&texte(v, "job_application_link"));
    Ok(OffreBrute {
        id_source,
        source: SOURCE.into(),
        titre: texte(v, "job_title"),
        entreprise: texte(v, "company_name"),
        lieu: texte(v, "job_location"),
        texte: texte(v, "job_overview"),
        url,
        lien_candidature: (!lien.is_empty()).then_some(lien),
        salaire: salaire(v),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texte_lu_dans_job_overview() {
        let v = serde_json::json!({"job_posting_id": "42", "job_title": "Data", "job_overview": "Python",
            "pay_range_Employer_est": "30000 - 42000", "pay_range_currency": "EUR", "pay_type": "ANNUAL"});
        let o = offre_depuis_json(&v).expect("offre lisible");
        assert_eq!(o.texte, "Python");
        assert_eq!(o.id(), "glassdoor-42");
        assert_eq!(
            o.salaire.as_deref(),
            Some("30\u{202F}000 – 42\u{202F}000 € / an (estimation employeur)")
        );
        assert_eq!(fourchette_lisible("3000 - 3000"), "3\u{202F}000");
    }

    #[test]
    fn texte_absent_reste_vide() {
        let v = serde_json::json!({"job_posting_id": "1", "job_title": "Data", "description": "ailleurs"});
        assert!(offre_depuis_json(&v).expect("lisible").texte.is_empty());
    }

    #[test]
    fn ndjson_accepte() {
        let lot = super::super::lot_depuis_snapshot(
            "{\"job_posting_id\":\"1\",\"job_title\":\"A\"}\n{\"error\":\"x\"}\n",
            &Glassdoor,
        )
        .expect("snapshot lisible");
        assert_eq!(lot.enregistrements, 2);
        assert_eq!(lot.offres.len(), 1);
        assert_eq!(lot.illisibles.len(), 1);
    }
}

#[cfg(test)]
mod liens {
    use super::offre_depuis_json;

    #[test]
    fn lien_javascript_du_fournisseur_neutralise() {
        let v = serde_json::json!({"job_posting_id": "7", "job_title": "Data", "job_overview": "x",
            "url": "javascript:alert(document.cookie)", "job_application_link": "data:text/html,x"});
        let o = offre_depuis_json(&v).expect("lisible");
        assert!(o.url.is_empty());
        assert!(o.lien_candidature.is_none());
    }
}
