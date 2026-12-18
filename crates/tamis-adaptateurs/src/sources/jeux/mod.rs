//! Jeux de données Bright Data (Web Scraper API) : un adaptateur par jeu, derrière un trait commun.
//! Chaque jeu dit ce qu'il envoie (entrée « discover_by=keyword ») et comment il lit un enregistrement.
//! Entrées et champs vérifiés dans le catalogue officiel `https://docs.brightdata.com/scrapers/<id>.json`.

pub mod glassdoor;
pub mod indeed;
pub mod linkedin;

use serde_json::Value;
use sha2::{Digest, Sha256};
use tamis_domaine::{OffreBrute, Recherche};
use tamis_services::ports::LotCollecte;

pub use glassdoor::Glassdoor;
pub use indeed::Indeed;
pub use linkedin::Linkedin;

/// Un jeu de données Bright Data.
pub trait JeuDonnees: Send + Sync {
    /// Nom lisible (« LinkedIn Jobs »).
    fn libelle(&self) -> &'static str;
    /// Préfixe des identifiants d'offre (« linkedin » → « linkedin-123 »).
    fn source(&self) -> &'static str;
    /// Une entrée « discover_by=keyword » pour cette recherche.
    fn entree(&self, recherche: &Recherche) -> Value;
    /// Lit un enregistrement ; `Err` si ce n'est pas une offre (erreur du fournisseur, format).
    fn offre(&self, v: &Value) -> Result<OffreBrute, String>;
    /// Vrai si l'enregistrement dit lui-même que l'annonce est close (expirée, candidatures fermées).
    fn close(&self, _v: &Value) -> bool {
        false
    }
}

/// Texte d'un champ (chaîne ou nombre), vide sinon.
#[must_use]
pub fn texte(v: &Value, cle: &str) -> String {
    match v.get(cle) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// Erreur signalée par le fournisseur dans l'enregistrement.
pub(crate) fn erreur_fournisseur(v: &Value) -> Result<(), String> {
    if !v.is_object() {
        return Err("enregistrement qui n'est pas un objet JSON".into());
    }
    if v.get("error").is_some() || v.get("error_code").is_some() {
        return Err(format!(
            "enregistrement en erreur chez le fournisseur : {}",
            texte(v, "error_code")
        ));
    }
    Ok(())
}

/// Identifiant fourni, ou empreinte du lien ; `Err` si ni l'un ni l'autre.
pub(crate) fn identifiant(id: String, url: &str) -> Result<String, String> {
    if !id.is_empty() {
        return Ok(id);
    }
    if url.is_empty() {
        return Err("enregistrement sans identifiant ni lien".into());
    }
    let empreinte = Sha256::digest(url.as_bytes());
    Ok(empreinte.iter().take(8).map(|o| format!("{o:02x}")).collect())
}

/// Texte brut d'un fragment HTML (balises retirées, entités courantes décodées).
#[must_use]
pub fn sans_html(html: &str) -> String {
    let mut sortie = String::new();
    let mut dans_balise = false;
    for c in html.chars() {
        match c {
            '<' => {
                dans_balise = true;
                sortie.push(' ');
            }
            '>' => dans_balise = false,
            _ if !dans_balise => sortie.push(c),
            _ => {}
        }
    }
    let decode = sortie
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&#39;", "'")
        .replace("&quot;", "\"");
    decode.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lit un snapshot complet : tableau JSON ou JSON par ligne (NDJSON). Les annonces closes sont
/// comptées à part, jamais rangées.
pub fn lot_depuis_snapshot(contenu: &str, jeu: &dyn JeuDonnees) -> Result<LotCollecte, String> {
    let enregistrements: Vec<Value> = match serde_json::from_str::<Value>(contenu) {
        Ok(Value::Array(liste)) => liste,
        Ok(objet @ Value::Object(_)) => vec![objet],
        Ok(_) => return Err("fichier d'offres inattendu : ni tableau ni objet".into()),
        Err(_) => contenu
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()
            .map_err(|e| format!("fichier d'offres illisible : {e}"))?,
    };
    let mut lot = LotCollecte {
        enregistrements: enregistrements.len() as u64,
        ..LotCollecte::default()
    };
    for (i, v) in enregistrements.iter().enumerate() {
        match jeu.offre(v) {
            Ok(_) if jeu.close(v) => lot.closes += 1,
            Ok(o) => lot.offres.push(o),
            Err(e) => lot.illisibles.push(format!("enregistrement {} : {e}", i + 1)),
        }
    }
    Ok(lot)
}

#[cfg(test)]
mod tests {
    #[test]
    fn html_retire() {
        assert_eq!(
            super::sans_html("<p>Python&nbsp;et <strong>SQL</strong></p>"),
            "Python et SQL"
        );
    }
}
