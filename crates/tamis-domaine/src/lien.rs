//! Liens venus de l'extérieur (fournisseur, moteur de recherche) : seuls les liens web sont gardés.
//! Un lien `javascript:` ou `data:` dans une offre s'exécuterait au clic sur « Voir l'offre ».

use url::{Host, Url};

/// Le lien s'il est `http(s)://` sans identifiants, sinon une chaîne vide.
#[must_use]
pub fn lien_web(brut: &str) -> String {
    let brut = brut.trim();
    match Url::parse(brut) {
        Ok(u)
            if matches!(u.scheme(), "http" | "https")
                && u.username().is_empty()
                && u.password().is_none()
                && u.host().is_some() =>
        {
            brut.to_string()
        }
        _ => String::new(),
    }
}

/// Page HTTPS publique (pas d'adresse privée, de port exotique ni de nom local) : seule page que
/// Tamis accepte de faire lire par un service extérieur.
#[must_use]
pub fn page_publique(brut: &str) -> bool {
    let Ok(u) = Url::parse(brut.trim()) else {
        return false;
    };
    if u.scheme() != "https" || !u.username().is_empty() || u.password().is_some() {
        return false;
    }
    if !matches!(u.port(), None | Some(443)) {
        return false;
    }
    match u.host() {
        Some(Host::Domain(d)) => {
            let d = d.to_ascii_lowercase();
            d.contains('.')
                && d.chars().any(|c| c.is_ascii_alphabetic())
                && ![".local", ".localhost", ".internal", ".test", ".invalid"]
                    .iter()
                    .any(|fin| d.ends_with(fin))
        }
        // Une adresse IP brute n'est jamais une page d'annonce publique.
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seuls_les_liens_web_passent() {
        assert_eq!(
            lien_web(" https://exemple.fr/offre/1 "),
            "https://exemple.fr/offre/1"
        );
        assert_eq!(lien_web("http://exemple.fr"), "http://exemple.fr");
        assert_eq!(lien_web("javascript:alert(1)"), "");
        assert_eq!(lien_web("JavaScript:alert(1)"), "");
        assert_eq!(lien_web("data:text/html,x"), "");
        assert_eq!(lien_web("https://moi:secret@exemple.fr"), "");
        assert_eq!(lien_web("/relatif"), "");
    }

    #[test]
    fn pages_publiques() {
        assert!(page_publique("https://fr.indeed.com/viewjob?jk=abc"));
        for refus in [
            "http://exemple.fr/offre",
            "https://127.0.0.1/x",
            "https://[::1]/x",
            "https://192.168.1.2/x",
            "https://intranet/x",
            "https://boite.local/x",
            "https://exemple.fr:8443/x",
            "https://a:b@exemple.fr/x",
            "ftp://exemple.fr/x",
        ] {
            assert!(!page_publique(refus), "{refus}");
        }
    }
}
