//! Comparaison lisible de deux textes (CV de base → CV adapté) : par lignes, puis par mots pour les
//! lignes retouchées. Sert à montrer ce qui a été adapté, jamais à décider de quoi que ce soit.

use serde::Serialize;

/// Au-delà, la comparaison ligne à ligne coûterait trop : on renvoie un bloc unique.
const LIGNES_MAX: usize = 1500;

/// Nature d'un morceau.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Genre {
    /// Identique au texte de base.
    Commun,
    /// Ajouté.
    Ajout,
    /// Retiré.
    Retrait,
}

/// Morceau de texte d'une ligne.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Segment {
    /// Nature.
    pub genre: Genre,
    /// Texte.
    pub texte: String,
}

/// Une ligne du rendu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LigneDiff {
    /// `commun`, `ajout`, `retrait` ou `modif` (ligne retouchée, détaillée par mots).
    pub genre: &'static str,
    /// Segments de la ligne.
    pub segments: Vec<Segment>,
}

/// Résultat de la comparaison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diff {
    /// Lignes dans l'ordre du texte adapté (les retraits sont intercalés).
    pub lignes: Vec<LigneDiff>,
    /// Lignes ajoutées.
    pub ajouts: usize,
    /// Lignes retirées.
    pub retraits: usize,
    /// Lignes retouchées.
    pub retouches: usize,
}

/// Plus longue sous-suite commune : opérations dans l'ordre.
fn operations<'a, T: PartialEq>(a: &'a [T], b: &'a [T]) -> Vec<(Genre, usize)> {
    let (n, m) = (a.len(), b.len());
    let mut t = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            t[i][j] = if a[i] == b[j] {
                t[i + 1][j + 1] + 1
            } else {
                t[i + 1][j].max(t[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut ops) = (0, 0, Vec::with_capacity(n + m));
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            ops.push((Genre::Commun, j));
            i += 1;
            j += 1;
        } else if j < m && (i == n || t[i][j + 1] > t[i + 1][j]) {
            ops.push((Genre::Ajout, j));
            j += 1;
        } else {
            ops.push((Genre::Retrait, i));
            i += 1;
        }
    }
    ops
}

fn mots(ligne: &str) -> Vec<String> {
    let mut sortie = Vec::new();
    let mut courant = String::new();
    for c in ligne.chars() {
        courant.push(c);
        if c.is_whitespace() {
            sortie.push(std::mem::take(&mut courant));
        }
    }
    if !courant.is_empty() {
        sortie.push(courant);
    }
    sortie
}

/// Détail par mots d'une ligne retouchée.
fn par_mots(avant: &str, apres: &str) -> Vec<Segment> {
    let (a, b) = (mots(avant), mots(apres));
    let mut segments: Vec<Segment> = Vec::new();
    for (genre, k) in operations(&a, &b) {
        let texte = if genre == Genre::Retrait { &a[k] } else { &b[k] };
        match segments.last_mut() {
            Some(s) if s.genre == genre => s.texte.push_str(texte),
            _ => segments.push(Segment {
                genre,
                texte: texte.clone(),
            }),
        }
    }
    segments
}

/// Deux lignes se ressemblent-elles assez pour être montrées comme une retouche ?
fn proches(a: &str, b: &str) -> bool {
    let propre = |l: &str| -> Vec<String> {
        l.split_whitespace()
            .map(|m| m.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
            .filter(|m| !m.is_empty())
            .collect()
    };
    let (ma, mb) = (propre(a), propre(b));
    let communs = ma.iter().filter(|m| mb.contains(m)).count();
    let total = ma.len().max(mb.len()).max(1);
    communs * 2 >= total
}

fn ligne(genre: Genre, texte: &str) -> LigneDiff {
    LigneDiff {
        genre: match genre {
            Genre::Commun => "commun",
            Genre::Ajout => "ajout",
            Genre::Retrait => "retrait",
        },
        segments: vec![Segment {
            genre,
            texte: texte.to_string(),
        }],
    }
}

/// Compare le texte de base au texte adapté.
#[must_use]
pub fn comparer(base: &str, adapte: &str) -> Diff {
    let a: Vec<&str> = base.lines().collect();
    let b: Vec<&str> = adapte.lines().collect();
    let mut diff = Diff {
        lignes: Vec::new(),
        ajouts: 0,
        retraits: 0,
        retouches: 0,
    };
    if a.len() > LIGNES_MAX || b.len() > LIGNES_MAX {
        diff.lignes = b.iter().map(|l| ligne(Genre::Commun, l)).collect();
        return diff;
    }
    let ops = operations(&a, &b);
    let mut k = 0;
    while k < ops.len() {
        if ops[k].0 == Genre::Commun {
            diff.lignes.push(ligne(Genre::Commun, b[ops[k].1]));
            k += 1;
            continue;
        }
        // Bloc de changements : les retraits et ajouts proches deviennent des lignes retouchées.
        let fin = ops[k..]
            .iter()
            .position(|(g, _)| *g == Genre::Commun)
            .map_or(ops.len(), |p| k + p);
        let retraits: Vec<&str> = ops[k..fin]
            .iter()
            .filter(|(g, _)| *g == Genre::Retrait)
            .map(|(_, i)| a[*i])
            .collect();
        let mut restants: Vec<&str> = retraits.clone();
        for (g, j) in &ops[k..fin] {
            if *g != Genre::Ajout {
                continue;
            }
            if let Some(p) = restants.iter().position(|r| proches(r, b[*j])) {
                let avant = restants.remove(p);
                diff.retouches += 1;
                diff.lignes.push(LigneDiff {
                    genre: "modif",
                    segments: par_mots(avant, b[*j]),
                });
            } else {
                diff.ajouts += 1;
                diff.lignes.push(ligne(Genre::Ajout, b[*j]));
            }
        }
        for r in restants {
            diff.retraits += 1;
            diff.lignes.push(ligne(Genre::Retrait, r));
        }
        k = fin;
    }
    diff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajout_retrait_et_retouche() {
        let base = "Inès\nPython et SQL\nAncienne ligne\nFin";
        let adapte = "Inès\nPython, SQL et Airflow\nFin\nNouvelle ligne";
        let d = comparer(base, adapte);
        assert_eq!(d.ajouts, 1);
        assert_eq!(d.retraits, 1);
        assert_eq!(d.retouches, 1);
        let modif = d.lignes.iter().find(|l| l.genre == "modif").expect("retouche");
        assert!(modif
            .segments
            .iter()
            .any(|s| s.genre == Genre::Ajout && s.texte.contains("Airflow")));
    }

    #[test]
    fn identiques() {
        let d = comparer("a\nb", "a\nb");
        assert_eq!(d.ajouts + d.retraits + d.retouches, 0);
        assert_eq!(d.lignes.len(), 2);
    }
}
