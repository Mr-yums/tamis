//! Fichier à télécharger : en-tête `Content-Disposition` avec un nom ASCII de repli et le nom UTF-8
//! encodé (RFC 6266).

/// En-tête `Content-Disposition` pour un nom de fichier quelconque.
#[must_use]
pub fn disposition(nom: &str) -> String {
    let ascii: String = nom
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let utf8: String = nom
        .bytes()
        .map(|o| {
            if o.is_ascii_alphanumeric() || o == b'.' || o == b'-' {
                (o as char).to_string()
            } else {
                format!("%{o:02X}")
            }
        })
        .collect();
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{utf8}")
}
