//! Garde de la langue sur les fichiers livrés : aucune marque de pluriel bricolée (« (s) »),
//! aucune double espace dans une chaîne affichée, aucun émoji dans l'interface, et le journal
//! garde une vraie espace entre le sujet et le verbe.

use std::path::{Path, PathBuf};

fn racine() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fichiers(dossier: &Path, extensions: &[&str], sortie: &mut Vec<PathBuf>) {
    let Ok(entrees) = std::fs::read_dir(dossier) else {
        return;
    };
    for e in entrees.flatten() {
        let chemin = e.path();
        if chemin.is_dir() {
            fichiers(&chemin, extensions, sortie);
        } else if chemin
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| extensions.contains(&x))
        {
            sortie.push(chemin);
        }
    }
}

/// Sources livrées (hors tests) : Rust, JavaScript, HTML, et les règles servies à l'agent.
fn livres() -> Vec<PathBuf> {
    let r = racine();
    let mut liste = Vec::new();
    fichiers(&r.join("web"), &["js", "html", "css"], &mut liste);
    fichiers(&r.join("crates"), &["rs"], &mut liste);
    liste.retain(|p| !p.components().any(|c| c.as_os_str() == "tests"));
    liste.push(r.join("docs/regles-agent.md"));
    liste
}

/// « inscrit(e) », « alerte(s) », « nouveau(x) » : une marque collée à un mot. Le paramètre
/// JavaScript `(e) =>` ou `catch (e) {` n'en est pas une (ni lettre collée avant, ni mot après).
fn pluriel_bricole(texte: &str) -> bool {
    let c: Vec<char> = texte.chars().collect();
    (1..c.len().saturating_sub(2)).any(|i| {
        let marque = c[i] == '(' && c[i + 2] == ')' && matches!(c[i + 1], 's' | 'e' | 'x');
        let colle = c[i - 1].is_alphabetic();
        let suite = c.get(i + 3).copied();
        let mot_suivant = c.get(i + 4).is_some_and(|x| x.is_alphabetic());
        let apres_mot = suite.is_none_or(|x| x == 's' || ".,;:»".contains(x))
            || suite.is_some_and(char::is_whitespace) && mot_suivant;
        marque && colle && apres_mot
    }) || texte.contains("(es)")
}

/// Chaînes entre guillemets doubles tenant sur une ligne.
fn chaines(ligne: &str) -> Vec<&str> {
    ligne.split('"').skip(1).step_by(2).collect()
}

#[test]
fn aucun_pluriel_bricole_ni_double_espace() {
    let mut fautes = Vec::new();
    for chemin in livres() {
        let Ok(texte) = std::fs::read_to_string(&chemin) else {
            continue;
        };
        let nom = chemin
            .strip_prefix(racine())
            .unwrap_or(&chemin)
            .display()
            .to_string();
        // Les tests unitaires en bas des fichiers Rust contiennent exprès des textes fautifs.
        let utile = texte.split("#[cfg(test)]").next().unwrap_or_default();
        for (n, ligne) in utile.lines().enumerate() {
            let rust = nom.ends_with(".rs");
            let zones: Vec<&str> = if rust { chaines(ligne) } else { vec![ligne] };
            if zones.iter().any(|z| pluriel_bricole(z)) {
                fautes.push(format!("{nom}:{} : pluriel bricolé", n + 1));
            }
            if ligne.trim_end().ends_with('\\') {
                continue;
            }
            for c in chaines(ligne) {
                if c.trim().len() > 2 && c.trim() == c && c.contains("  ") {
                    fautes.push(format!("{nom}:{} : double espace dans « {c} »", n + 1));
                }
            }
        }
    }
    assert!(fautes.is_empty(), "fautes :\n{}", fautes.join("\n"));
}

#[test]
fn aucun_emoji_dans_l_interface() {
    let mut fautes = Vec::new();
    let mut web = Vec::new();
    fichiers(&racine().join("web"), &["js", "html"], &mut web);
    for chemin in web {
        let texte = std::fs::read_to_string(&chemin).unwrap_or_default();
        for c in texte.chars() {
            let code = u32::from(c);
            let emoji = (0x1F300..=0x1FAFF).contains(&code) || (0x2600..=0x27BF).contains(&code);
            if emoji {
                fautes.push(format!("{} : « {c} »", chemin.display()));
            }
        }
    }
    assert!(fautes.is_empty(), "émojis :\n{}", fautes.join("\n"));
}

#[test]
fn le_journal_separe_le_sujet_du_verbe() {
    let js = std::fs::read_to_string(racine().join("web/js/activite.js")).expect("activite.js");
    assert!(
        js.contains("</span> ${h(e.action)}"),
        "le sujet et le verbe doivent être séparés par une vraie espace"
    );
    assert!(!js.contains("</span>${h(e.action)}"), "nom collé au verbe");
}
