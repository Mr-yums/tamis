//! Secret : une valeur qui ne s'affiche jamais (Debug masqué).

/// Valeur secrète (clé d'API, mot de passe d'application). Jamais journalisée.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    /// Enveloppe une valeur ; espaces de tête et de fin retirés (copier-coller).
    #[must_use]
    pub fn new(valeur: &str) -> Self {
        Self(valeur.trim().to_string())
    }

    /// Valeur en clair, à n'utiliser qu'au moment de l'appel.
    #[must_use]
    pub fn exposer(&self) -> &str {
        &self.0
    }

    /// Forme masquée affichable : « •••• » suivi des 4 derniers caractères (rien de plus si la valeur
    /// est trop courte pour en montrer sans la dévoiler).
    #[must_use]
    pub fn masque(&self) -> String {
        let n = self.0.chars().count();
        if n < 12 {
            return "••••".into();
        }
        let fin: String = self.0.chars().skip(n - 4).collect();
        format!("•••• {fin}")
    }

    /// Vrai si la valeur est vide.
    #[must_use]
    pub fn est_vide(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(***)")
    }
}

#[cfg(test)]
mod tests {
    use super::Secret;

    #[test]
    fn debug_masque() {
        assert_eq!(format!("{:?}", Secret::new("abc")), "Secret(***)");
    }

    #[test]
    fn masque_quatre_derniers() {
        assert_eq!(Secret::new("abcdefghijklmnop").masque(), "•••• mnop");
        assert_eq!(Secret::new("court").masque(), "••••");
    }
}
