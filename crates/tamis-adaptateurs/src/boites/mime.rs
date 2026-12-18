//! Composition d'un message MIME : lettre en corps, CV adapté en pièce
//! jointe. Tout le texte libre est encodé en base64 (aucune injection d'en-tête possible).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use sha2::{Digest, Sha256};
use tamis_services::ports::MessageBrouillon;

fn en_tete_utf8(texte: &str) -> String {
    format!("=?UTF-8?B?{}?=", STANDARD.encode(texte.as_bytes()))
}

fn base64_lignes(texte: &str) -> String {
    let brut = STANDARD.encode(texte.as_bytes());
    brut.as_bytes()
        .chunks(76)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join("\r\n")
}

fn encoder_nom(nom: &str) -> String {
    nom.bytes()
        .map(|o| {
            if o.is_ascii_alphanumeric() || b".-_".contains(&o) {
                (o as char).to_string()
            } else {
                format!("%{o:02X}")
            }
        })
        .collect()
}

/// Adresse sûre pour un en-tête : rien qui puisse couper la ligne.
fn adresse_sure(adresse: &str) -> Option<&str> {
    let a = adresse.trim();
    (!a.is_empty() && a.contains('@') && !a.contains(|c: char| c.is_whitespace() || "<>,;\"".contains(c)))
        .then_some(a)
}

/// Compose le message (fins de ligne CRLF, prêt pour IMAP APPEND).
#[must_use]
pub fn composer(message: &MessageBrouillon, expediteur: &str, date_rfc2822: &str) -> String {
    let frontiere = format!(
        "tamis-{:x}",
        Sha256::digest(format!("{}{}{date_rfc2822}", message.objet, message.corps).as_bytes())
    );
    let mut m = String::new();
    if let Some(de) = adresse_sure(expediteur) {
        m.push_str(&format!("From: <{de}>\r\n"));
    }
    if let Some(a) = message.destinataire.as_deref().and_then(adresse_sure) {
        m.push_str(&format!("To: <{a}>\r\n"));
    }
    m.push_str(&format!("Subject: {}\r\n", en_tete_utf8(&message.objet)));
    m.push_str(&format!("Date: {}\r\n", date_rfc2822.replace(['\r', '\n'], " ")));
    m.push_str("MIME-Version: 1.0\r\n");
    m.push_str(&format!(
        "Content-Type: multipart/mixed; boundary=\"{frontiere}\"\r\n\r\n"
    ));
    m.push_str(&format!("--{frontiere}\r\n"));
    m.push_str("Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n");
    m.push_str(&base64_lignes(&message.corps));
    m.push_str("\r\n");
    if let Some((nom, contenu)) = &message.piece_jointe {
        m.push_str(&format!("--{frontiere}\r\n"));
        m.push_str("Content-Type: text/markdown; charset=utf-8\r\n");
        m.push_str(&format!(
            "Content-Disposition: attachment; filename*=UTF-8''{}\r\n",
            encoder_nom(nom)
        ));
        m.push_str("Content-Transfer-Encoding: base64\r\n\r\n");
        m.push_str(&base64_lignes(contenu));
        m.push_str("\r\n");
    }
    m.push_str(&format!("--{frontiere}--\r\n"));
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(objet: &str) -> MessageBrouillon {
        MessageBrouillon {
            destinataire: Some("rh@example.com".into()),
            objet: objet.into(),
            corps: "Bonjour,\nje candidate.".into(),
            piece_jointe: Some(("CV-Inès.md".into(), "# CV".into())),
        }
    }

    #[test]
    fn objet_encode_sans_injection() {
        let m = composer(
            &message("Candidature\r\nBcc: pirate@example.com"),
            "moi@example.com",
            "date",
        );
        assert!(!m.contains("Bcc:"));
        assert!(m.contains("To: <rh@example.com>"));
        assert!(m.contains("filename*=UTF-8''CV-In%C3%A8s.md"));
    }

    #[test]
    fn corps_en_base64() {
        let m = composer(&message("Objet"), "moi@example.com", "date");
        assert!(m.contains(&STANDARD.encode("Bonjour,\nje candidate.")));
        assert!(m.ends_with("--\r\n"));
    }
}
