//! Vérifications locales et gratuites des saisies de l'écran Réglages. Aucun message ne reprend la
//! valeur saisie.

use crate::secret::Secret;

/// Format plausible d'une clé d'API Bright Data (vérification locale, gratuite).
pub(super) fn format_cle_brightdata(cle: &Secret) -> Result<(), String> {
    let v = cle.exposer();
    let n = v.chars().count();
    if !(16..=200).contains(&n) {
        return Err("une clé Bright Data fait au moins 16 caractères".into());
    }
    if v.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("la clé ne doit contenir ni espace ni retour à la ligne".into());
    }
    Ok(())
}

/// Adresse e-mail plausible.
pub(super) fn format_adresse(adresse: &str) -> Result<String, String> {
    let a = adresse.trim().to_lowercase();
    let ok = a.len() <= 254
        && a.split_once('@').is_some_and(|(l, d)| {
            !l.is_empty() && d.contains('.') && !d.starts_with('.') && !d.ends_with('.')
        })
        && !a.contains(|c: char| c.is_whitespace() || c.is_control() || c == '"');
    if ok {
        Ok(a)
    } else {
        Err("adresse e-mail invalide".into())
    }
}

/// Mot de passe d'application : Google l'affiche en 4 groupes de 4 lettres ; les espaces sont retirés.
pub(super) fn mot_de_passe_application(adresse: &str, brut: &str) -> Result<Secret, String> {
    let sans_espaces: String = brut.chars().filter(|c| !c.is_whitespace()).collect();
    if sans_espaces.is_empty() {
        return Err("mot de passe d'application vide".into());
    }
    if sans_espaces.chars().any(char::is_control) {
        return Err("caractère invalide dans le mot de passe".into());
    }
    let google = adresse.ends_with("@gmail.com") || adresse.ends_with("@googlemail.com");
    if google && !(sans_espaces.len() == 16 && sans_espaces.chars().all(|c| c.is_ascii_alphabetic())) {
        return Err(
            "un mot de passe d'application Google fait 16 lettres (ex. « abcd efgh ijkl mnop »)".into(),
        );
    }
    Ok(Secret::new(&sans_espaces))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert!(format_cle_brightdata(&Secret::new("court")).is_err());
        assert!(format_cle_brightdata(&Secret::new("abc def ghi jkl mno pqr")).is_err());
        assert!(format_cle_brightdata(&Secret::new("0123456789abcdef0123")).is_ok());
        assert_eq!(
            format_adresse(" Ines@Example.com ").as_deref(),
            Ok("ines@example.com")
        );
        assert!(format_adresse("pas-une-adresse").is_err());
        assert!(mot_de_passe_application("x@gmail.com", "abcd efgh ijkl mnop").is_ok());
        assert!(mot_de_passe_application("x@gmail.com", "monvraimotdepasse!").is_err());
        assert!(mot_de_passe_application("demo@example.com", "demo-demo-demo-demo").is_ok());
    }
}
