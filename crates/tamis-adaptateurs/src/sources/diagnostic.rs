//! Journal de diagnostic des réponses Bright Data (recherche web) : statut HTTP, taille, en-têtes
//! d'erreur de Bright Data et début du corps. La clé n'y figure jamais (masquée si le corps la
//! contenait). Statut et taille au niveau `info` ; l'extrait du corps au niveau `debug`
//! (`TAMIS_JOURNAL=info,tamis_adaptateurs::sources=debug`) ; le corps entier au niveau `trace`.

use crate::secret::Secret;

/// Caractères du corps recopiés dans le journal de diagnostic.
pub const EXTRAIT_MAX: usize = 500;

/// En-têtes d'erreur posés par Bright Data (aucun secret).
const ENTETES_ERREUR: [&str; 3] = ["x-brd-err-code", "x-brd-err-msg", "x-brd-error"];

/// Corps entier, sur une ligne, clé masquée.
fn masquer(corps: &str, cle: &Secret) -> String {
    let cle = cle.exposer();
    let propre = if cle.is_empty() {
        corps.to_string()
    } else {
        corps.replace(cle, "[clé masquée]")
    };
    propre.replace(['\n', '\r'], " ")
}

/// Début du corps, sur une ligne, clé masquée.
#[must_use]
pub fn extrait(corps: &str, cle: &Secret) -> String {
    masquer(corps, cle)
        .chars()
        .take(EXTRAIT_MAX)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// En-têtes d'erreur Bright Data présents, « nom=valeur » séparés par des virgules.
#[must_use]
pub fn entetes_erreur(entetes: &reqwest::header::HeaderMap) -> String {
    ENTETES_ERREUR
        .iter()
        .filter_map(|n| {
            entetes
                .get(*n)
                .and_then(|v| v.to_str().ok())
                .map(|v| format!("{n}={}", v.chars().take(160).collect::<String>()))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Écrit une réponse dans le journal.
pub fn journaliser(etape: &str, statut: u16, erreurs: &str, corps: &str, cle: &Secret) {
    tracing::info!(etape, statut, octets = corps.len(), erreurs, "réponse Bright Data");
    tracing::debug!(etape, statut, extrait = %extrait(corps, cle), "corps Bright Data (début)");
    if tracing::enabled!(tracing::Level::TRACE) {
        tracing::trace!(etape, corps = %masquer(corps, cle), "corps Bright Data (entier)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_cle_ne_sort_jamais() {
        let cle = Secret::new("abc123secret");
        let e = extrait("erreur pour abc123secret\nligne", &cle);
        assert!(!e.contains("abc123secret"));
        assert!(e.contains("[clé masquée]"));
        assert!(!e.contains('\n'));
        assert_eq!(extrait(&"x".repeat(900), &cle).chars().count(), EXTRAIT_MAX);
    }
}
