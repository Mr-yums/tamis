//! Lecture d'une page de résultats de recherche renvoyée par Bright Data (`brd_json=1`) : liste
//! `organic` de `{link, title, description}`. Un format inattendu est une ERREUR, jamais « aucun
//! résultat » : une recherche vide et une réponse illisible ne disent pas la même chose.

use serde_json::Value;
use tamis_domaine::lien::lien_web;
use url::Url;

/// Un résultat de recherche utilisable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resultat {
    /// Lien direct (redirection Google déballée).
    pub lien: String,
    /// Titre affiché par le moteur.
    pub titre: String,
    /// Extrait affiché par le moteur.
    pub extrait: String,
}

/// Déballe un lien de redirection Google lisible (`/url?q=…`) ; une redirection opaque (`/goto?url=…`)
/// devient un lien Google absolu, déballé ensuite par `redirection` ; sinon le lien tel quel s'il est web.
#[must_use]
pub fn lien_direct(brut: &str) -> String {
    let brut = brut.trim();
    let absolu = if brut.starts_with("/url?") || brut.starts_with("/goto?") {
        format!("https://www.google.com{brut}")
    } else {
        brut.to_string()
    };
    if let Ok(u) = Url::parse(&absolu) {
        let google = matches!(u.host_str(), Some("www.google.com" | "google.com"));
        if google && u.path() == "/url" {
            if let Some((_, cible)) = u.query_pairs().find(|(k, _)| k == "q" || k == "url") {
                return lien_web(&cible);
            }
        }
    }
    lien_web(&absolu)
}

/// Lit la réponse JSON du moteur. `Err` si le format n'est pas celui attendu.
pub fn lire_resultats(corps: &str) -> Result<Vec<Resultat>, String> {
    let v: Value = serde_json::from_str(corps).map_err(|_| {
        "réponse du moteur illisible (pas du JSON) : aucune conclusion sur les offres".to_string()
    })?;
    let Some(organiques) = v.get("organic").and_then(Value::as_array) else {
        return Err("réponse du moteur sans liste de résultats : aucune conclusion sur les offres".into());
    };
    let texte = |x: &Value, cle: &str| {
        x.get(cle)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let resultats: Vec<Resultat> = organiques
        .iter()
        .filter_map(|x| {
            let lien = lien_direct(&texte(x, "link"));
            let titre = texte(x, "title");
            (!lien.is_empty() && !titre.is_empty()).then(|| Resultat {
                lien,
                titre,
                extrait: texte(x, "description"),
            })
        })
        .collect();
    if !organiques.is_empty() && resultats.is_empty() {
        return Err(format!(
            "{} résultats reçus mais aucun lien exploitable : ce n'est pas une recherche sans résultat",
            organiques.len()
        ));
    }
    Ok(resultats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirection_google_deballee() {
        assert_eq!(
            lien_direct("/url?q=https://fr.indeed.com/viewjob%3Fjk%3Dabc&sa=U"),
            "https://fr.indeed.com/viewjob?jk=abc"
        );
        assert_eq!(
            lien_direct("https://exemple.fr/offre/1"),
            "https://exemple.fr/offre/1"
        );
        assert_eq!(lien_direct("javascript:alert(1)"), "");
    }

    #[test]
    fn formats_inattendus_sont_des_erreurs() {
        assert!(lire_resultats("<html>").is_err());
        assert!(lire_resultats("{\"general\":{}}").is_err());
        assert!(lire_resultats("{\"organic\":[{\"title\":\"x\"}]}").is_err());
        assert_eq!(lire_resultats("{\"organic\":[]}"), Ok(vec![]));
        let r = lire_resultats(
            "{\"organic\":[{\"link\":\"https://a.fr/offres/1\",\"title\":\"Data\",\"description\":\"Lyon\"}]}",
        )
        .expect("lisible");
        assert_eq!(r[0].titre, "Data");
    }
}
