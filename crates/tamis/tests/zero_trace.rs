//! Garde anti-fuite : les fichiers livrés (code, interface, docs client, exemples, Docker) ne doivent
//! contenir aucune trace de l'atelier d'origine (noms internes, chemins de machine).

use std::path::{Path, PathBuf};

/// Mots interdits, assemblés à l'exécution pour que ce fichier ne se dénonce pas lui-même.
fn interdits() -> Vec<String> {
    [
        ["OX", "IO"],
        ["Yu", "ms"],
        ["Search", "MyJob"],
        ["Orion", "X"],
        ["/ho", "me/"],
    ]
    .iter()
    .map(|p| p.concat().to_lowercase())
    .collect()
}

fn fichiers(dossier: &Path, sortie: &mut Vec<PathBuf>) {
    let Ok(entrees) = std::fs::read_dir(dossier) else {
        return;
    };
    for e in entrees.flatten() {
        let chemin = e.path();
        if chemin.is_dir() {
            fichiers(&chemin, sortie);
        } else {
            sortie.push(chemin);
        }
    }
}

/// GARDE — ne pas supprimer : protège la garde zéro fuite. Voir AGENTS.md.
#[test]
fn garde_aucun_fichier_livre_ne_trahit_son_origine() {
    let racine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut liste = Vec::new();
    for d in ["crates", "web", "docs", "exemples", "docker"] {
        fichiers(&racine.join(d), &mut liste);
    }
    for f in [
        "Cargo.toml",
        "Dockerfile",
        "docker-compose.yml",
        "README.md",
        "AGENTS.md",
        "CLAUDE.md",
        ".gitattributes",
    ] {
        liste.push(racine.join(f));
    }
    let interdits = interdits();
    let mut fuites = Vec::new();
    // Documents internes (exclus de l'archive livrée par .gitattributes) : non vérifiés.
    let interne = |c: &&PathBuf| c.components().any(|p| p.as_os_str() == "interne");
    for chemin in liste
        .iter()
        .filter(|c| !c.ends_with("zero_trace.rs"))
        .filter(|c| !interne(c))
    {
        let Ok(contenu) = std::fs::read_to_string(chemin) else {
            continue;
        };
        let bas = contenu.to_lowercase();
        for mot in interdits.iter().filter(|m| bas.contains(m.as_str())) {
            fuites.push(format!("{} : « {mot} »", chemin.display()));
        }
    }
    assert!(fuites.is_empty(), "traces trouvées :\n{}", fuites.join("\n"));
}
