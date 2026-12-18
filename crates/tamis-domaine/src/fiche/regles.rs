//! Extraction de la fiche PAR RÈGLES, sans IA : en-tête (nom, titre, contact), puis sections
//! reconnues par leur titre (« Compétences », « Expériences », « Formation », « Langues », « En bref »).
//! Ce qui n'est pas reconnu reste vide et s'affiche « à compléter » : rien n'est deviné.

use regex::Regex;

use super::{Champ, FicheProfil, Origine, LISTE_MAX};
use crate::texte::{couper, plier};
use crate::vocabulaire::competences_trouvees;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Entete,
    Resume,
    Competences,
    Experiences,
    Formations,
    Langues,
    Autre,
}

const TITRES: [(Section, &[&str]); 5] = [
    (
        Section::Resume,
        &[
            "en bref",
            "profil",
            "resume",
            "a propos",
            "summary",
            "about",
            "presentation",
            "objectif",
        ],
    ),
    (
        Section::Competences,
        &["competences", "skills", "savoir-faire", "technologies", "stack"],
    ),
    (
        Section::Experiences,
        &["experience", "parcours", "work experience", "emplois"],
    ),
    (
        Section::Formations,
        &["formation", "diplome", "etudes", "education", "cursus"],
    ),
    (Section::Langues, &["langue", "languages"]),
];

/// Section annoncée par un titre de ligne (« ## Expériences », « COMPÉTENCES », « Formation : »).
fn titre_de_section(ligne: &str) -> Option<Section> {
    let brut = ligne.trim();
    let niveau = brut.chars().take_while(|c| *c == '#').count();
    let texte = brut.trim_start_matches('#').trim().trim_end_matches(':').trim();
    let court = texte.chars().count() <= 40 && !texte.is_empty();
    let majuscules = texte.chars().any(char::is_alphabetic)
        && texte
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(char::is_uppercase);
    let est_titre =
        (1..=2).contains(&niveau) || (niveau == 0 && court && (brut.ends_with(':') || majuscules));
    if !est_titre {
        return None;
    }
    let plie = plier(texte);
    let section = TITRES
        .iter()
        .find(|(_, mots)| mots.iter().any(|m| plie.starts_with(m)))
        .map(|(s, _)| *s);
    // « # Prénom Nom » : un titre de niveau 1 inconnu est le nom, pas une section.
    match (section, niveau) {
        (None, 1) => None,
        (s, _) => Some(s.unwrap_or(Section::Autre)),
    }
}

fn puce(ligne: &str) -> Option<&str> {
    let l = ligne.trim();
    l.strip_prefix("- ")
        .or_else(|| l.strip_prefix("* "))
        .or_else(|| l.strip_prefix("• "))
        .map(str::trim)
}

fn regex(motif: &str) -> Option<Regex> {
    Regex::new(motif).ok()
}

/// Lignes du CV rangées par section.
fn decouper(cv: &str) -> Vec<(Section, String)> {
    let mut section = Section::Entete;
    let mut lignes = Vec::new();
    for ligne in cv.lines() {
        if let Some(s) = titre_de_section(ligne) {
            section = s;
            continue;
        }
        if !ligne.trim().is_empty() {
            lignes.push((section, ligne.trim().to_string()));
        }
    }
    lignes
}

/// Fiche tirée du CV par règles.
#[must_use]
pub fn extraire(cv: &str) -> FicheProfil {
    let lignes = decouper(cv);
    let de = |s: Section| {
        lignes
            .iter()
            .filter(move |(x, _)| *x == s)
            .map(|(_, l)| l.as_str())
    };
    let champ = |v: &str| Champ::new(v, Origine::Regles, cv);
    let liste = |valeurs: Vec<String>| -> Vec<Champ> {
        let mut vus: Vec<String> = Vec::new();
        valeurs
            .into_iter()
            .map(|v| v.trim().trim_end_matches(['.', ';']).trim().to_string())
            .filter(|v| !v.is_empty() && v.chars().count() <= super::VALEUR_MAX)
            .filter(|v| {
                let p = plier(v);
                let nouveau = !vus.contains(&p);
                vus.push(p);
                nouveau
            })
            .take(LISTE_MAX)
            .map(|v| champ(&v))
            .collect()
    };
    let mut fiche = FicheProfil::default();
    entete(&mut fiche, &de(Section::Entete).collect::<Vec<_>>(), cv);
    let resume: Vec<&str> = de(Section::Resume).map(|l| puce(l).unwrap_or(l)).collect();
    fiche.resume = champ(&couper(&resume.join(" "), super::VALEUR_MAX));
    fiche.competences = liste(competences(&de(Section::Competences).collect::<Vec<_>>(), cv));
    fiche.experiences = liste(experiences(cv, &de(Section::Experiences).collect::<Vec<_>>()));
    fiche.formations = liste(
        de(Section::Formations)
            .map(|l| puce(l).unwrap_or(l).to_string())
            .collect(),
    );
    fiche.langues = liste(
        de(Section::Langues)
            .map(|l| puce(l).unwrap_or(l).to_string())
            .collect(),
    );
    fiche
}

fn entete(fiche: &mut FicheProfil, lignes: &[&str], cv: &str) {
    let champ = |v: &str| Champ::new(v, Origine::Regles, cv);
    let courriel = regex(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}");
    let tel = regex(r"(?:\+\d{2,3}\s?|\b0)[1-9](?:[\s.-]?\d{2}){4}\b");
    let tete: Vec<&str> = lignes.iter().take(8).copied().collect();
    let trouver = |r: &Option<Regex>| {
        tete.iter()
            .find_map(|l| r.as_ref().and_then(|r| r.find(l)).map(|m| m.as_str().to_string()))
    };
    if let Some(e) = trouver(&courriel) {
        fiche.email = champ(&e);
    }
    if let Some(t) = trouver(&tel) {
        fiche.telephone = champ(&t);
    }
    let contact = |l: &str| {
        courriel.as_ref().is_some_and(|r| r.is_match(l)) || tel.as_ref().is_some_and(|r| r.is_match(l))
    };
    let mut texte = tete.iter().filter(|l| !contact(l));
    if let Some(nom) = texte.next() {
        fiche.nom = champ(nom.trim_start_matches('#').trim());
    }
    if let Some(titre) = texte.next().filter(|l| l.chars().count() <= 160) {
        let court = titre.split([' ', '\u{a0}']).collect::<Vec<_>>().join(" ");
        let avant = court
            .split(" — ")
            .next()
            .and_then(|t| t.split(" | ").next())
            .unwrap_or(&court);
        fiche.titre = champ(avant.trim());
    }
    // Lieu : sur la ligne de contact, le morceau qui n'est ni l'e-mail ni le téléphone.
    if let Some(ligne) = tete.iter().find(|l| contact(l)) {
        let lieu = ligne.split(['·', '|', '•']).map(str::trim).find(|m| {
            !m.is_empty() && !contact(m) && m.chars().any(char::is_alphabetic) && !m.contains("http")
        });
        if let Some(l) = lieu {
            fiche.lieu = champ(l);
        }
    }
}

/// Compétences : éléments des puces de la section (« Langages : Python, SQL » → Python, SQL) ; à défaut
/// de section, les termes du vocabulaire présents dans le CV.
fn competences(lignes: &[&str], cv: &str) -> Vec<String> {
    if lignes.is_empty() {
        return competences_trouvees(&plier(cv))
            .iter()
            .map(|t| t.libelle.to_string())
            .collect();
    }
    lignes
        .iter()
        .map(|l| puce(l).unwrap_or(l))
        .map(|l| {
            l.split_once(" : ")
                .or_else(|| l.split_once(": "))
                .map_or(l, |(_, apres)| apres)
        })
        .flat_map(|l| l.split([',', ';']))
        .map(|m| m.trim().to_string())
        .filter(|m| m.chars().count() <= 80)
        .collect()
}

/// Expériences : sous-titres (« ### Poste — Entreprise (2021 – 2023) ») de la section ; à défaut, ses
/// lignes qui portent une année.
fn experiences(cv: &str, lignes: &[&str]) -> Vec<String> {
    let mut dans = false;
    let mut sous_titres = Vec::new();
    for l in cv.lines() {
        if let Some(s) = titre_de_section(l) {
            dans = s == Section::Experiences;
            continue;
        }
        if dans && l.trim_start().starts_with("###") {
            sous_titres.push(l.trim().trim_start_matches('#').trim().to_string());
        }
    }
    if !sous_titres.is_empty() {
        return sous_titres;
    }
    let annee = regex(r"\b(19|20)\d{2}\b");
    lignes
        .iter()
        .filter(|l| annee.as_ref().is_some_and(|r| r.is_match(l)))
        .map(|l| puce(l).unwrap_or(l).to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CV: &str = include_str!("../../../../exemples/cv-ines-garnier.md");

    #[test]
    fn cv_d_exemple_lu_par_regles() {
        let f = extraire(CV);
        assert_eq!(f.nom.valeur, "Inès Garnier");
        assert_eq!(f.titre.valeur, "Développeuse Python / Data Engineer");
        assert_eq!(f.email.valeur, "ines.garnier@example.com");
        assert_eq!(f.telephone.valeur, "06 00 00 00 00");
        assert_eq!(f.lieu.valeur, "Lyon (69003)");
        assert!(f
            .resume
            .valeur
            .starts_with("Développeuse Python spécialisée data"));
        assert!(f.competences.iter().any(|c| c.valeur == "Python (5 ans)"));
        assert!(f.competences.iter().any(|c| c.valeur == "FastAPI"));
        assert_eq!(f.experiences.len(), 3);
        assert!(f.experiences[0]
            .valeur
            .starts_with("Data Engineer — Lumen Analytics"));
        assert_eq!(f.formations.len(), 2);
        assert_eq!(f.langues.len(), 2);
        assert!(f.a_completer().is_empty());
        assert!(f.hors_cv().is_empty(), "{:?}", f.hors_cv());
    }

    #[test]
    fn cv_en_texte_brut_sans_sections() {
        let f = extraire("Camille Exemple\nDéveloppeur Java\nJ'ai travaillé avec Python et Docker.");
        assert_eq!(f.nom.valeur, "Camille Exemple");
        assert_eq!(f.titre.valeur, "Développeur Java");
        assert!(f.competences.iter().any(|c| c.valeur == "Python"));
        let manque = f.a_completer();
        assert!(
            manque.contains(&"E-mail") && manque.contains(&"Expériences"),
            "{manque:?}"
        );
    }

    #[test]
    fn titres_en_majuscules_et_deux_points() {
        let cv = "Jo Martin\nComptable\nEXPÉRIENCES\n- 2019-2024 Cabinet Durand, comptable\nLangues :\nAnglais courant";
        let f = extraire(cv);
        assert_eq!(f.experiences.len(), 1);
        assert_eq!(f.langues[0].valeur, "Anglais courant");
    }
}
