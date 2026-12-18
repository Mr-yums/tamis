//! PDF minimal d'un texte Markdown (CV, lettre) : A4, Helvetica, titres en gras, puces, coupure des
//! lignes et des pages. Sans dépendance ni entrée/sortie : des octets en mémoire. Les caractères hors
//! de l'encodage WinAnsi (celui des polices standard) deviennent « ? » : rien n'est inventé.

use std::fmt::Write as _;

const LARGEUR: f32 = 595.0;
const HAUTEUR: f32 = 842.0;
const MARGE: f32 = 56.0;
/// Largeur moyenne d'un caractère d'Helvetica, en fraction du corps (approximation prudente).
const CHASSE: f32 = 0.53;

/// Une ligne mise en forme : police (1 = normale, 2 = grasse), corps, retrait, texte encodé.
struct Ligne {
    police: u8,
    corps: f32,
    retrait: f32,
    octets: Vec<u8>,
    espace_avant: f32,
}

/// Encode un caractère en WinAnsi (CP1252).
fn winansi(c: char) -> u8 {
    match c {
        '\u{20}'..='\u{7E}' => c as u8,
        '\u{A0}' | '\u{202F}' | '\u{2009}' => b' ',
        '\u{A1}'..='\u{FF}' => u8::try_from(u32::from(c)).unwrap_or(b'?'),
        '€' => 0x80,
        '‚' => 0x82,
        '„' => 0x84,
        '…' => 0x85,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '™' => 0x99,
        'œ' => 0x9C,
        'Œ' => 0x8C,
        'Ÿ' => 0x9F,
        _ => b'?',
    }
}

fn nettoyer(texte: &str) -> String {
    texte.replace("**", "").replace("__", "").replace('`', "")
}

/// Coupe un texte en lignes qui tiennent dans `largeur` points.
fn couper(texte: &str, corps: f32, largeur: f32) -> Vec<String> {
    let max = ((largeur / (corps * CHASSE)) as usize).max(10);
    let mut lignes = Vec::new();
    let mut courante = String::new();
    for mot in texte.split_whitespace() {
        let n = courante.chars().count();
        if n > 0 && n + 1 + mot.chars().count() > max {
            lignes.push(std::mem::take(&mut courante));
        }
        if !courante.is_empty() {
            courante.push(' ');
        }
        courante.push_str(mot);
    }
    if !courante.is_empty() || lignes.is_empty() {
        lignes.push(courante);
    }
    lignes
}

fn mettre_en_forme(markdown: &str) -> Vec<Ligne> {
    let utile = LARGEUR - 2.0 * MARGE;
    let mut sortie = Vec::new();
    for brute in markdown.lines() {
        let ligne = brute.trim_end();
        let (police, corps, retrait, puce, texte, avant) = if let Some(t) = ligne.strip_prefix("# ") {
            (2, 17.0, 0.0, "", t, 6.0)
        } else if let Some(t) = ligne.strip_prefix("## ") {
            (2, 12.5, 0.0, "", t, 10.0)
        } else if let Some(t) = ligne.strip_prefix("### ") {
            (2, 11.0, 0.0, "", t, 6.0)
        } else if let Some(t) = ligne
            .trim_start()
            .strip_prefix("- ")
            .or_else(|| ligne.trim_start().strip_prefix("* "))
        {
            (1, 10.0, 12.0, "• ", t, 0.0)
        } else {
            (1, 10.0, 0.0, "", ligne, 0.0)
        };
        if texte.trim().is_empty() {
            sortie.push(Ligne {
                police,
                corps: 10.0,
                retrait: 0.0,
                octets: Vec::new(),
                espace_avant: -6.0,
            });
            continue;
        }
        for (i, morceau) in couper(&nettoyer(texte), corps, utile - retrait - 10.0)
            .into_iter()
            .enumerate()
        {
            let prefixe = if i == 0 {
                puce
            } else if puce.is_empty() {
                ""
            } else {
                "  "
            };
            sortie.push(Ligne {
                police,
                corps,
                retrait,
                octets: format!("{prefixe}{morceau}").chars().map(winansi).collect(),
                espace_avant: if i == 0 { avant } else { 0.0 },
            });
        }
    }
    sortie
}

fn echapper(octets: &[u8]) -> Vec<u8> {
    let mut s = Vec::with_capacity(octets.len() + 8);
    for &o in octets {
        if matches!(o, b'(' | b')' | b'\\') {
            s.push(b'\\');
        }
        s.push(o);
    }
    s
}

/// Flux de contenu de chaque page.
fn pages(lignes: &[Ligne]) -> Vec<Vec<u8>> {
    let mut pages = Vec::new();
    let mut flux: Vec<u8> = Vec::new();
    let mut y = HAUTEUR - MARGE;
    for l in lignes {
        let pas = l.corps * 1.35 + l.espace_avant;
        if y - pas < MARGE && !flux.is_empty() {
            pages.push(std::mem::take(&mut flux));
            y = HAUTEUR - MARGE;
        }
        y -= pas;
        if l.octets.is_empty() {
            continue;
        }
        flux.extend_from_slice(
            format!(
                "BT /F{} {:.1} Tf {:.1} {:.1} Td (",
                l.police,
                l.corps,
                MARGE + l.retrait,
                y
            )
            .as_bytes(),
        );
        flux.extend(echapper(&l.octets));
        flux.extend_from_slice(b") Tj ET\n");
    }
    pages.push(flux);
    pages
}

/// Rend un texte Markdown en PDF (octets).
#[must_use]
pub fn markdown_en_pdf(titre: &str, markdown: &str) -> Vec<u8> {
    let flux = pages(&mettre_en_forme(markdown));
    let n = flux.len();
    // Objets : 1 catalogue, 2 pages, 3-4 polices, 5 infos, puis (page, contenu) par page.
    let mut objets: Vec<Vec<u8>> = Vec::new();
    objets.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: String = (0..n).fold(String::new(), |mut s, i| {
        let _ = write!(s, "{} 0 R ", 6 + 2 * i);
        s
    });
    objets.push(format!("<< /Type /Pages /Kids [{kids}] /Count {n} >>").into_bytes());
    for police in ["Helvetica", "Helvetica-Bold"] {
        objets.push(
            format!("<< /Type /Font /Subtype /Type1 /BaseFont /{police} /Encoding /WinAnsiEncoding >>")
                .into_bytes(),
        );
    }
    let mut infos = b"<< /Producer (Tamis) /Title (".to_vec();
    infos.extend(echapper(&titre.chars().map(winansi).collect::<Vec<u8>>()));
    infos.extend_from_slice(b") >>");
    objets.push(infos);
    for (i, contenu) in flux.into_iter().enumerate() {
        objets.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {LARGEUR} {HAUTEUR}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
                7 + 2 * i
            )
            .into_bytes(),
        );
        let mut c = format!("<< /Length {} >>\nstream\n", contenu.len()).into_bytes();
        c.extend(contenu);
        c.extend_from_slice(b"\nendstream");
        objets.push(c);
    }
    let mut pdf = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut positions = Vec::with_capacity(objets.len());
    for (i, o) in objets.iter().enumerate() {
        positions.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        pdf.extend_from_slice(o);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref = pdf.len();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objets.len() + 1);
    for p in positions {
        let _ = writeln!(table, "{p:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objets.len() + 1
    );
    pdf.extend_from_slice(table.as_bytes());
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_valide_avec_accents() {
        let pdf = markdown_en_pdf("CV", "# Inès Garnier\n## Compétences\n- Python (5 ans), œuvre « ok » — 35 %\nTexte (entre parenthèses).");
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        // « è » encodé en WinAnsi (0xE8), parenthèses échappées.
        assert!(pdf.windows(3).any(|w| w == [b'I', b'n', 0xE8]));
        assert!(pdf.windows(2).any(|w| w == b"\\("));
        let texte = String::from_utf8_lossy(&pdf);
        assert!(texte.contains("/Count 1"));
    }

    #[test]
    fn long_texte_sur_plusieurs_pages() {
        let long = "- une ligne de CV assez longue pour remplir la page\n".repeat(120);
        let pdf = markdown_en_pdf("CV", &long);
        assert!(String::from_utf8_lossy(&pdf).contains("/Count 3"));
    }

    #[test]
    fn xref_pointe_sur_les_objets() {
        let pdf = markdown_en_pdf("CV", "Bonjour");
        let debut = pdf.windows(5).position(|w| w == b"xref\n").expect("xref");
        let table = String::from_utf8_lossy(&pdf[debut..]).to_string();
        let premiere = table.lines().nth(3).expect("entrée");
        let position: usize = premiere[..10].parse().expect("nombre");
        assert!(pdf[position..].starts_with(b"1 0 obj"));
    }
}
