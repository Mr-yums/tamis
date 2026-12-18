//! Résultats d'une recherche web d'offres : distinguer une ANNONCE individuelle d'une page de liste
//! ou d'annuaire, repérer une annonce expirée ou pourvue, et lire l'intitulé d'un titre de résultat.
//! Règles pures, sans appel : rien n'est déduit de la requête, seulement de l'adresse et du texte.

use url::Url;

use crate::texte::plier;

/// Nature d'un résultat de recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    /// Annonce individuelle probable : sa page sera lue.
    Annonce,
    /// Page de recherche, liste d'offres ou annuaire : jamais comptée comme offre.
    Liste,
    /// Autre page web (article, page d'entreprise) : pas une annonce identifiée.
    Autre,
}

fn hote_est(hote: &str, domaine: &str) -> bool {
    hote == domaine || hote.ends_with(&format!(".{domaine}"))
}

/// Classe un lien de résultat de recherche.
#[must_use]
pub fn nature(lien: &str, titre: &str) -> Nature {
    let Ok(u) = Url::parse(lien) else {
        return Nature::Autre;
    };
    let hote = u.host_str().unwrap_or("").to_ascii_lowercase();
    let chemin = u.path().to_ascii_lowercase();
    let chemin = chemin.trim_end_matches('/');
    let a_param = |cle: &str| u.query_pairs().any(|(k, v)| k == cle && !v.is_empty());
    let segments: Vec<&str> = chemin.split('/').filter(|s| !s.is_empty()).collect();
    if hote_est(&hote, "linkedin.com") {
        return if chemin.starts_with("/jobs/view/") {
            Nature::Annonce
        } else if chemin.starts_with("/jobs") {
            Nature::Liste
        } else {
            Nature::Autre
        };
    }
    if hote_est(&hote, "indeed.com") {
        return if matches!(chemin, "/viewjob" | "/rc/clk") && a_param("jk") {
            Nature::Annonce
        } else {
            Nature::Liste
        };
    }
    if hote_est(&hote, "upwork.com") {
        return if chemin.contains("/freelance-jobs/apply/") {
            Nature::Annonce
        } else {
            Nature::Liste
        };
    }
    if hote_est(&hote, "freelancer.com") {
        // /projects/<catégorie>/<projet>
        return if segments.first() == Some(&"projects") && segments.len() >= 3 {
            Nature::Annonce
        } else {
            Nature::Liste
        };
    }
    if hote_est(&hote, "welcometothejungle.com") {
        // /fr/companies/<entreprise>/jobs/<annonce>
        return match segments.iter().position(|s| *s == "jobs") {
            Some(i) if i + 1 < segments.len() && segments.contains(&"companies") => Nature::Annonce,
            _ => Nature::Liste,
        };
    }
    if hote_est(&hote, "francetravail.fr") {
        return if chemin.contains("/offres/recherche/detail/") {
            Nature::Annonce
        } else {
            Nature::Liste
        };
    }
    if hote_est(&hote, "hellowork.com") {
        return if segments.last().is_some_and(|s| {
            s.ends_with(".html") && s.trim_end_matches(".html").chars().all(|c| c.is_ascii_digit())
        }) {
            Nature::Annonce
        } else {
            Nature::Liste
        };
    }
    if hote_est(&hote, "glassdoor.fr") || hote_est(&hote, "glassdoor.com") {
        // Vu en vrai (14/12/2026) : /Emploi/rust-emplois-SRCH_KO0,4.htm est une LISTE.
        return if chemin.contains("/job-listing/") || a_param("jl") {
            Nature::Annonce
        } else {
            Nature::Liste
        };
    }
    if hote_est(&hote, "apec.fr") {
        return if chemin.contains("detail-offre") {
            Nature::Annonce
        } else {
            Nature::Liste
        };
    }
    liste_generique(&u, &segments, titre)
}

/// Règles communes aux autres sites (sites carrière, petits sites d'emploi).
fn liste_generique(u: &Url, segments: &[&str], titre: &str) -> Nature {
    let recherche = u
        .query_pairs()
        .any(|(k, _)| matches!(k.as_ref(), "q" | "query" | "search" | "keywords" | "k"));
    let mots_liste = [
        "search",
        "recherche",
        "rechercher",
        "resultats",
        "annuaire",
        "profiles",
        "hire",
    ];
    if recherche || segments.iter().any(|s| mots_liste.contains(s)) {
        return Nature::Liste;
    }
    let titre = plier(titre);
    if titre
        .split_whitespace()
        .zip(titre.split_whitespace().skip(1))
        .any(|(n, mot)| {
            let mot = mot.trim_end_matches("(s)").trim_end_matches('s');
            n.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ' ')
                && matches!(mot, "offre" | "emploi" | "job" | "poste" | "annonce")
        })
    {
        return Nature::Liste;
    }
    let racines = [
        "job", "jobs", "offre", "offres", "emploi", "emplois", "careers", "carriere", "poste", "annonce",
        "mission", "missions", "projects",
    ];
    match segments.iter().position(|s| racines.contains(s)) {
        Some(i) if i + 1 < segments.len() => Nature::Annonce,
        Some(_) => Nature::Liste,
        None => Nature::Autre,
    }
}

/// Phrases qui signalent une annonce close (texte plié : minuscules, sans accents).
const CLOSE: [&str; 16] = [
    "offre expiree",
    "offre pourvue",
    "offre cloturee",
    "poste deja pourvu",
    "this job expired",
    "annonce expiree",
    "offre n'est plus disponible",
    "annonce n'est plus disponible",
    "offre n'est plus en ligne",
    "poste pourvu",
    "poste a ete pourvu",
    "mission pourvue",
    "n'accepte plus de candidatures",
    "no longer accepting applications",
    "this job has expired",
    "job is no longer available",
];

/// La phrase (pliée) qui montre que l'annonce est close, si le texte en contient une.
#[must_use]
pub fn annonce_close(texte: &str) -> Option<String> {
    let plie = plier(texte);
    CLOSE
        .iter()
        .find(|motif| plie.contains(*motif))
        .map(|motif| (*motif).to_string())
}

/// Vrai si le texte lu parle de la recherche : au moins un mot-clé (3 lettres ou plus) s'y trouve.
/// Constaté en vrai (14/12/2026) : une annonce Apec lue sans navigateur rend la coquille du site
/// (menus, connexion) sans le texte de l'offre, affiché par script ; ce texte-là n'est pas une annonce.
#[must_use]
pub fn texte_parle_de(texte: &str, mots_cles: &str) -> bool {
    let plie = plier(texte);
    let mots: Vec<String> = plier(mots_cles)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| m.chars().count() >= 3)
        .map(str::to_string)
        .collect();
    mots.is_empty() || mots.iter().any(|m| plie.contains(m.as_str()))
}

/// Suffixes de site retirés des titres de résultats (« … | Indeed.com »).
const SITES: [&str; 9] = [
    "indeed",
    "linkedin",
    "welcome to the jungle",
    "hellowork",
    "apec",
    "france travail",
    "glassdoor",
    "jobteaser",
    "monster",
];

/// Retire « Offre emploi », « Offre d'emploi » ou « Emploi » en tête d'un titre de résultat.
fn sans_prefixe(intitule: &str) -> String {
    let plie = plier(intitule);
    for prefixe in ["offre d'emploi ", "offre d’emploi ", "offre emploi ", "emploi "] {
        if plie.starts_with(prefixe) {
            let reste: String = intitule.chars().skip(prefixe.chars().count()).collect();
            if !reste.trim().is_empty() {
                return reste.trim().to_string();
            }
        }
    }
    intitule.to_string()
}

/// Intitulé et entreprise lus dans le titre d'un résultat (« Data Engineer H/F - Ciril - Lyon | Indeed »).
/// L'entreprise n'est donnée que si le titre a au moins trois parties ; sinon elle reste vide.
#[must_use]
pub fn titre_et_entreprise(titre: &str) -> (String, String) {
    let mut parties: Vec<String> = titre
        .split(['|', '–', '—'])
        .flat_map(|p| p.split(" - "))
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    while parties.len() > 1
        && parties
            .last()
            .is_some_and(|p| SITES.iter().any(|s| plier(p).contains(s)))
    {
        parties.pop();
    }
    let intitule = sans_prefixe(&parties.first().cloned().unwrap_or_default());
    let entreprise = if parties.len() >= 3 {
        parties.get(1).cloned().unwrap_or_default()
    } else {
        String::new()
    };
    (intitule, entreprise)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coquille_de_site_sans_l_offre() {
        let coquille = "Recherche emploi | Apec ## Vous avez déjà un compte ? Candidat Recruteur";
        assert!(!texte_parle_de(coquille, "développeur Python"));
        assert!(texte_parle_de("# Développeur PYTHON - IA H/F", "developpeur python"));
        assert!(texte_parle_de("n'importe quoi", "C#"));
    }

    #[test]
    fn listes_vues_en_vrai() {
        let glassdoor = "https://www.glassdoor.fr/Emploi/rust-emplois-SRCH_KO0,4.htm";
        assert_eq!(nature(glassdoor, "311 emploi(s) pour Rust, France"), Nature::Liste);
        assert_eq!(
            nature("https://exemple.fr/emploi/rust-bordeaux", "311 emploi(s) pour Rust"),
            Nature::Liste
        );
        assert_eq!(
            nature("https://www.glassdoor.fr/job-listing/dev-rust-acme-JV_IC1.htm?jl=123", "Dev Rust"),
            Nature::Annonce
        );
    }

    #[test]
    fn annonces_et_listes() {
        let cas = [
            ("https://fr.indeed.com/viewjob?jk=abc123", Nature::Annonce),
            ("https://fr.indeed.com/jobs?q=data&l=Lyon", Nature::Liste),
            ("https://fr.indeed.com/q-data-l-lyon-emplois.html", Nature::Liste),
            (
                "https://fr.linkedin.com/jobs/view/data-engineer-4012",
                Nature::Annonce,
            ),
            ("https://fr.linkedin.com/jobs/data-emplois-lyon", Nature::Liste),
            (
                "https://www.welcometothejungle.com/fr/companies/ciril/jobs/data-engineer_lyon",
                Nature::Annonce,
            ),
            (
                "https://www.welcometothejungle.com/fr/jobs?query=data",
                Nature::Liste,
            ),
            (
                "https://www.hellowork.com/fr-fr/emplois/58123456.html",
                Nature::Annonce,
            ),
            (
                "https://www.hellowork.com/fr-fr/emploi/metier_data.html",
                Nature::Liste,
            ),
            (
                "https://candidat.francetravail.fr/offres/recherche/detail/190XYZ",
                Nature::Annonce,
            ),
            (
                "https://www.apec.fr/candidat/recherche-emploi.html/emploi/detail-offre/17",
                Nature::Annonce,
            ),
            (
                "https://carrieres.exemple.fr/offres/data-engineer-lyon",
                Nature::Annonce,
            ),
            ("https://carrieres.exemple.fr/offres", Nature::Liste),
            ("https://exemple.fr/recherche/offres/data", Nature::Liste),
            ("https://blog.exemple.fr/devenir-data-engineer", Nature::Autre),
            (
                "https://www.upwork.com/freelance-jobs/apply/Data-pipeline_~01ab/",
                Nature::Annonce,
            ),
            ("https://www.upwork.com/hire/python-developers/", Nature::Liste),
            (
                "https://www.freelancer.com/projects/python/etl-pipeline-airflow",
                Nature::Annonce,
            ),
            ("https://www.freelancer.com/jobs/python/", Nature::Liste),
            (
                "https://exemple.fr/missions/data-engineer-airflow",
                Nature::Annonce,
            ),
        ];
        for (lien, attendu) in cas {
            assert_eq!(nature(lien, ""), attendu, "{lien}");
        }
        assert_eq!(
            nature("https://exemple.fr/emplois/x", "1 245 offres Data Lyon"),
            Nature::Liste
        );
    }

    #[test]
    fn annonce_close_reperee() {
        assert!(annonce_close("Désolé, cette offre n’est plus disponible.").is_some());
        assert!(annonce_close("Le poste a été pourvu").is_some());
        assert!(annonce_close("This job has expired on Indeed").is_some());
        assert!(annonce_close("Nous recrutons un Data Engineer en CDI.").is_none());
    }

    #[test]
    fn titre_lu_sans_inventer_l_entreprise() {
        assert_eq!(
            titre_et_entreprise("Data Engineer H/F - Ciril Group - Lyon (69) | Indeed.com"),
            ("Data Engineer H/F".into(), "Ciril Group".into())
        );
        assert_eq!(
            titre_et_entreprise("Offre emploi Développeur Python - IA Lyon (69) en CDI - Niji | Jobintree").0,
            "Développeur Python"
        );
        assert_eq!(
            titre_et_entreprise("Data Engineer - LinkedIn"),
            ("Data Engineer".into(), String::new())
        );
    }
}
