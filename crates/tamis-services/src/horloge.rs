//! Lecture de l'heure locale (fuseau du conteneur, variable TZ).

/// Date et heure courantes, RFC 3339.
#[must_use]
pub fn horodatage() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

/// Date du jour, AAAA-MM-JJ.
#[must_use]
pub fn aujourd_hui() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Horodatage RFC 3339 rendu lisible (« 14/12/2026 à 17:16 ») ; tel quel s'il est illisible.
#[must_use]
pub fn lisible(horodatage: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(horodatage).map_or_else(
        |_| horodatage.to_string(),
        |d| d.format("%d/%m/%Y à %H:%M").to_string(),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn horodatage_lisible() {
        assert_eq!(super::lisible("2026-12-14T17:16:15+01:00"), "14/12/2026 à 17:16");
        assert_eq!(super::lisible("hier"), "hier");
    }
}
