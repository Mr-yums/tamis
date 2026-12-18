//! Thème centralisé : toutes les couleurs, ombres colorées, polices et rayons de l'interface vivent dans
//! `web/css/theme.css`. Les autres fichiers de `web/css/`, la page `web/index.html` et le JavaScript n'en
//! écrivent aucun en dur. Ainsi, changer l'apparence = modifier un seul fichier.
//!
//! Si ce test casse après une modification : déplace la valeur dans `web/css/theme.css` (nouvelle
//! variable, clair + sombre si besoin) et utilise `var(--ta-variable)` à l'endroit voulu.

use std::path::PathBuf;

const THEME: &str = "theme.css";

/// Couleurs nommées refusées hors du thème (`transparent` et `currentColor` restent permis).
const COULEURS_NOMMEES: &[&str] = &[
    "white", "black", "red", "green", "blue", "orange", "yellow", "purple", "gray", "grey", "pink", "violet",
    "teal", "navy", "silver", "gold", "brown", "cyan", "magenta",
];

fn web() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web")
}

fn lire(chemin: &PathBuf) -> String {
    std::fs::read_to_string(chemin).expect("fichier de web/ lisible")
}

/// Fichiers d'un dossier ayant l'extension donnée, triés.
fn fichiers(dossier: &str, extension: &str) -> Vec<PathBuf> {
    let mut liste: Vec<PathBuf> = std::fs::read_dir(web().join(dossier))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    liste.retain(|c| c.extension().is_some_and(|x| x == extension));
    liste.sort();
    liste
}

/// Retire les commentaires `/* … */` (les commentaires peuvent citer des couleurs).
fn sans_commentaires(css: &str) -> String {
    let mut sortie = String::new();
    let mut reste = css;
    while let Some(debut) = reste.find("/*") {
        sortie.push_str(&reste[..debut]);
        reste = reste[debut..]
            .find("*/")
            .map_or("", |fin| &reste[debut + fin + 2..]);
    }
    sortie.push_str(reste);
    sortie
}

/// Déclarations `propriété: valeur` d'une feuille (sélecteurs et accolades ignorés).
fn declarations(css: &str) -> Vec<(String, String)> {
    css.split(['{', '}', ';'])
        .filter_map(|bloc| {
            let (prop, valeur) = bloc.split_once(':')?;
            let prop = prop.trim();
            let propre = prop.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
            (propre && !prop.is_empty()).then(|| (prop.to_lowercase(), valeur.trim().to_lowercase()))
        })
        .collect()
}

/// Vrai si le texte contient une couleur écrite en dur : `#abc`, `#aabbcc`, `rgb(`, `hsl(`…
fn couleur_en_dur(texte: &str) -> Option<String> {
    let bas = texte.to_lowercase();
    for fonction in ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "lab("] {
        if bas.contains(fonction) {
            return Some(fonction.to_string());
        }
    }
    let octets = bas.as_bytes();
    for (i, _) in bas.match_indices('#') {
        let n = octets[i + 1..]
            .iter()
            .take_while(|c| c.is_ascii_hexdigit())
            .count();
        let suivant = octets.get(i + 1 + n).copied().unwrap_or(b' ');
        if matches!(n, 3 | 4 | 6 | 8)
            && !(suivant.is_ascii_alphanumeric() || suivant == b'-' || suivant == b'_')
        {
            return Some(bas[i..i + 1 + n].to_string());
        }
    }
    None
}

fn mots(valeur: &str) -> impl Iterator<Item = &str> {
    valeur.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
}

/// Rayon permis hors du thème : une variable, 0, 50 % (cercle) ou un micro-arrondi de 1 à 4 px.
fn rayon_permis(valeur: &str) -> bool {
    valeur.contains("var(--")
        || valeur
            .split_whitespace()
            .all(|v| matches!(v, "0" | "50%" | "1px" | "2px" | "3px" | "4px" | "!important"))
}

#[test]
fn garde_theme_centralise_aucune_couleur_police_ni_rayon_hors_du_theme() {
    let mut fautes = Vec::new();
    for chemin in fichiers("css", "css") {
        let nom = chemin
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if nom == THEME {
            continue;
        }
        for (prop, valeur) in declarations(&sans_commentaires(&lire(&chemin))) {
            if let Some(c) = couleur_en_dur(&valeur) {
                fautes.push(format!("{nom} : {prop} contient la couleur « {c} »"));
            }
            if !prop.starts_with("--") {
                if let Some(m) = mots(&valeur).find(|m| COULEURS_NOMMEES.contains(m)) {
                    fautes.push(format!("{nom} : {prop} contient la couleur nommée « {m} »"));
                }
            }
            let police = prop == "font-family" || prop == "font";
            if police && !(valeur.contains("var(--") || valeur == "inherit") {
                fautes.push(format!("{nom} : {prop} écrit une police en dur ({valeur})"));
            }
            if prop == "border-radius" && !rayon_permis(&valeur) {
                fautes.push(format!("{nom} : border-radius en dur ({valeur})"));
            }
        }
    }
    let page = lire(&web().join("index.html"));
    if let Some(c) = couleur_en_dur(&page) {
        fautes.push(format!("index.html contient la couleur « {c} »"));
    }
    for chemin in fichiers("js", "js") {
        let js = lire(&chemin).to_lowercase();
        if let Some(f) = ["rgb(", "rgba(", "hsl(", "hsla("]
            .iter()
            .find(|f| js.contains(**f))
        {
            fautes.push(format!("{} contient « {f} »", chemin.display()));
        }
    }
    assert!(
        fautes.is_empty(),
        "valeurs de thème hors de web/css/theme.css (les y déplacer) :\n{}",
        fautes.join("\n")
    );
}

/// Noms de variables `--nom` trouvés dans un texte après le motif donné (`var(` ou début de déclaration).
fn variables_utilisees(css: &str) -> Vec<(String, bool)> {
    css.match_indices("var(--")
        .map(|(i, _)| {
            let reste = &css[i + 4..];
            let fin = reste.find([',', ')']).unwrap_or(reste.len());
            (reste[..fin].trim().to_string(), reste[fin..].starts_with(','))
        })
        .collect()
}

#[test]
fn garde_theme_chaque_variable_utilisee_est_definie() {
    let theme = sans_commentaires(&lire(&web().join("css").join(THEME)));
    assert!(
        theme.contains(":root"),
        "theme.css doit garder le bloc :root (thème clair)"
    );
    assert!(
        theme.contains("[data-theme=\"sombre\"]"),
        "theme.css doit garder le bloc [data-theme=\"sombre\"]"
    );
    let mut definies: Vec<String> = Vec::new();
    let mut textes = vec![lire(&web().join("index.html"))];
    for chemin in fichiers("css", "css") {
        textes.push(sans_commentaires(&lire(&chemin)));
    }
    for chemin in fichiers("js", "js") {
        let js = lire(&chemin);
        definies.extend(js.match_indices("setProperty(\"--").filter_map(|(i, _)| {
            let reste = &js[i + 13..];
            reste.find('"').map(|f| reste[..f].to_string())
        }));
    }
    for t in &textes {
        definies.extend(
            declarations(t)
                .into_iter()
                .filter(|(p, _)| p.starts_with("--"))
                .map(|(p, _)| p),
        );
    }
    let mut manquantes: Vec<String> = textes
        .iter()
        .flat_map(|t| variables_utilisees(t))
        .filter(|(nom, repli)| !repli && !definies.contains(&nom.to_lowercase()))
        .map(|(nom, _)| nom)
        .collect();
    manquantes.sort();
    manquantes.dedup();
    assert!(
        manquantes.is_empty(),
        "variables utilisées mais définies nulle part (à ajouter dans theme.css) : {manquantes:?}"
    );
}
