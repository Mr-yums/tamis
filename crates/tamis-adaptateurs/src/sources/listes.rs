//! Pages de LISTE d'offres (résultats d'un site d'emploi) : la recherche Google renvoie surtout des
//! listes, rarement des annonces individuelles. Une liste lue en Markdown (1 crédit) donne les liens
//! de ses annonces ; seuls ceux que `nature` reconnaît comme annonces sont gardés.
//! Constaté en vrai le 14/12/2026 : une page de recherche Indeed lue par Web Unlocker donne ~15
//! liens `/rc/clk?jk=…` ; ils sont ramenés à l'adresse stable `/viewjob?jk=…`.

use std::collections::HashSet;

use tamis_domaine::annonce::{nature, Nature};
use tamis_domaine::lien::{lien_web, page_publique};
use tamis_domaine::{Mode, Recherche};
use url::Url;

use super::serp::Resultat;

/// Sites dont une page de liste se lit sans compte et donne des liens d'annonces.
const SITES_LISIBLES: [&str; 5] = [
    "indeed.com",
    "hellowork.com",
    "welcometothejungle.com",
    "apec.fr",
    "francetravail.fr",
];

fn hote_de(u: &Url) -> String {
    u.host_str().unwrap_or("").to_ascii_lowercase()
}

fn sur(hote: &str, site: &str) -> bool {
    hote == site || hote.ends_with(&format!(".{site}"))
}

/// Vrai si le lien est une liste d'offres d'un site lisible.
#[must_use]
pub fn liste_lisible(lien: &str, titre: &str) -> bool {
    let Ok(u) = Url::parse(lien) else {
        return false;
    };
    let hote = hote_de(&u);
    nature(lien, titre) == Nature::Liste
        && page_publique(lien)
        && SITES_LISIBLES.iter().any(|s| sur(&hote, s))
}

/// Domaine Indeed du pays (code sur deux lettres).
fn domaine_indeed(pays: &str) -> &'static str {
    match pays.to_ascii_uppercase().as_str() {
        "BE" => "be.indeed.com",
        "CH" => "ch.indeed.com",
        "LU" => "lu.indeed.com",
        "CA" => "ca.indeed.com",
        _ => "fr.indeed.com",
    }
}

/// Page de recherche Indeed pour une recherche (repli quand Google ne donne aucune liste lisible).
#[must_use]
pub fn liste_indeed(recherche: &Recherche) -> String {
    let mut mots = recherche.mots_cles.replace('"', "").trim().to_string();
    if recherche.mode == Mode::Freelance && !mots.to_lowercase().contains("freelance") {
        mots.push_str(" freelance");
    }
    let base = format!("https://{}/jobs", domaine_indeed(&recherche.pays));
    match Url::parse_with_params(&base, &[("q", mots.as_str()), ("l", recherche.lieu.trim())]) {
        Ok(u) => u.to_string(),
        Err(_) => base,
    }
}

/// Adresse stable d'une annonce : `/rc/clk?jk=X` (lien de suivi Indeed) → `/viewjob?jk=X`.
#[must_use]
pub fn adresse_stable(lien: &str) -> String {
    let Ok(u) = Url::parse(lien) else {
        return lien.to_string();
    };
    let hote = hote_de(&u);
    if sur(&hote, "indeed.com") && matches!(u.path(), "/rc/clk" | "/viewjob") {
        if let Some((_, jk)) = u.query_pairs().find(|(k, v)| k == "jk" && !v.is_empty()) {
            if jk.chars().all(|c| c.is_ascii_alphanumeric()) {
                return format!("https://{hote}/viewjob?jk={jk}");
            }
        }
    }
    lien.to_string()
}

/// Liens Markdown `[texte](cible)` d'un texte ; la cible peut contenir des parenthèses équilibrées.
fn liens_markdown(texte: &str) -> Vec<(String, String)> {
    let mut liens = Vec::new();
    let mut reste = texte;
    while let Some(i) = reste.find("](") {
        let avant = &reste[..i];
        let intitule = avant.rfind('[').map(|d| &avant[d + 1..]).unwrap_or("");
        let apres = &reste[i + 2..];
        let mut profondeur = 0usize;
        let mut fin = apres.len();
        for (j, c) in apres.char_indices() {
            match c {
                '(' => profondeur += 1,
                ')' if profondeur == 0 => {
                    fin = j;
                    break;
                }
                ')' => profondeur -= 1,
                c if c.is_whitespace() => {
                    fin = j;
                    break;
                }
                _ => {}
            }
        }
        liens.push((intitule.trim().to_string(), apres[..fin].to_string()));
        reste = &apres[fin..];
    }
    liens
}

/// Annonces individuelles citées par une page de liste lue en Markdown (adresse `base`).
#[must_use]
pub fn annonces_de_la_liste(markdown: &str, base: &str) -> Vec<Resultat> {
    let Ok(base) = Url::parse(base) else {
        return Vec::new();
    };
    let mut vus = HashSet::new();
    liens_markdown(markdown)
        .into_iter()
        .filter_map(|(intitule, cible)| {
            let absolu = base.join(&cible).ok()?;
            let lien = adresse_stable(&lien_web(absolu.as_str()));
            let titre = intitule.replace(['*', '#', '_'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
            let garde = !lien.is_empty()
                && !titre.is_empty()
                && nature(&lien, &titre) == Nature::Annonce
                && page_publique(&lien)
                && vus.insert(lien.clone());
            garde.then(|| Resultat {
                lien,
                titre,
                extrait: String::new(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liens_markdown_avec_parentheses() {
        let l = liens_markdown("[A (Lyon)](https://x.fr/q-dev-l-lyon-(69)-emplois.html) et [B](/rc/clk?jk=1)");
        assert_eq!(l[0].1, "https://x.fr/q-dev-l-lyon-(69)-emplois.html");
        assert_eq!(l[1], ("B".into(), "/rc/clk?jk=1".into()));
    }

    #[test]
    fn indeed_ramene_a_viewjob() {
        assert_eq!(
            adresse_stable("https://fr.indeed.com/rc/clk?jk=ca98af07&bb=xx&vjs=3"),
            "https://fr.indeed.com/viewjob?jk=ca98af07"
        );
        assert_eq!(adresse_stable("https://a.fr/offres/1"), "https://a.fr/offres/1");
    }

    #[test]
    fn listes_lisibles() {
        assert!(liste_lisible("https://fr.indeed.com/q-python-l-lyon-(69)-emplois.html", "Emplois Python"));
        assert!(!liste_lisible("https://fr.indeed.com/viewjob?jk=1", "Dev"));
        assert!(!liste_lisible("https://www.linkedin.com/jobs/python-jobs", "Python"));
    }
}
