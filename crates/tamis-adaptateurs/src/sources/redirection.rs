//! Liens de redirection opaques de Google (`/goto?url=CAES…`, `/url?…` sans cible lisible) : la
//! recherche les renvoie souvent à la place du lien direct. Une requête GET directe à Google, SANS
//! suivre la redirection et sans Bright Data (aucun crédit, aucune clé), lit l'en-tête `Location`.
//! Un lien qui ne se déballe pas est écarté et compté : il ne devient jamais une offre.

use std::time::Duration;

use tamis_domaine::lien::lien_web;
use url::Url;

use super::serp::Resultat;

/// Hôte des redirections Google.
pub const GOOGLE: &str = "https://www.google.com";
/// Délai d'une lecture de redirection.
const DELAI: Duration = Duration::from_secs(10);

/// Vrai si le lien est une redirection Google à déballer.
#[must_use]
pub fn est_redirection_google(lien: &str) -> bool {
    Url::parse(lien).is_ok_and(|u| {
        u.scheme() == "https"
            && matches!(u.host_str(), Some("www.google.com" | "google.com"))
            && matches!(u.path(), "/goto" | "/url")
    })
}

/// Déballe les redirections Google d'une liste de résultats.
pub struct Deballeur {
    client: reqwest::Client,
    google: String,
}

impl Deballeur {
    /// `google` : base des redirections (`GOOGLE`, ou un serveur simulé en test).
    #[must_use]
    pub fn new(google: &str) -> Self {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(DELAI)
            .build()
            .unwrap_or_default();
        Self {
            client,
            google: google.trim_end_matches('/').to_string(),
        }
    }

    /// Cible d'une redirection, ou `None` si Google ne la donne pas.
    async fn cible(&self, lien: &str) -> Option<String> {
        let u = Url::parse(lien).ok()?;
        let adresse = format!("{}{}?{}", self.google, u.path(), u.query().unwrap_or(""));
        let reponse = self.client.get(adresse).send().await.ok()?;
        if !reponse.status().is_redirection() {
            return None;
        }
        let location = reponse.headers().get("location")?.to_str().ok()?;
        let cible = lien_web(location);
        (!cible.is_empty() && !est_redirection_google(&cible)).then_some(cible)
    }

    /// Remplace chaque redirection par sa cible ; rend aussi le nombre de liens non déballés.
    pub async fn deballer(&self, resultats: Vec<Resultat>) -> (Vec<Resultat>, u64) {
        let mut gardes = Vec::with_capacity(resultats.len());
        let mut perdus = 0;
        for mut r in resultats {
            if !est_redirection_google(&r.lien) {
                gardes.push(r);
                continue;
            }
            match self.cible(&r.lien).await {
                Some(cible) => {
                    r.lien = cible;
                    gardes.push(r);
                }
                None => perdus += 1,
            }
        }
        (gardes, perdus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnait_les_redirections() {
        assert!(est_redirection_google("https://www.google.com/goto?url=CAES12&gsessionid=x"));
        assert!(est_redirection_google("https://google.com/url?sa=t"));
        assert!(!est_redirection_google("https://www.google.com/search?q=x"));
        assert!(!est_redirection_google("https://fr.indeed.com/viewjob?jk=1"));
    }
}
