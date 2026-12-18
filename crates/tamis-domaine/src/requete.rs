//! Requêtes envoyées aux fournisseurs, selon le mode (emploi / freelance) :
//! - moteur de recherche : mots-clés + lieu + « offre d'emploi » / « mission freelance », sans opérateur ;
//! - jeux de données (LinkedIn, Indeed, Glassdoor) : mots-clés seuls, « freelance » ajouté en mode
//!   freelance car ces jeux n'ont pas de filtre de contrat utilisable.

use crate::recherche::Recherche;

/// Requête de moteur de recherche : mots-clés + lieu + « offre d'emploi » (ou « mission
/// freelance »), SANS opérateurs. Constaté en vrai le 14/12/2026 : avec plusieurs `site:` reliés par
/// OR, Google (via Bright Data) ne rend aucun résultat ; le tri annonce / liste se fait après.
#[must_use]
pub fn requete(recherche: &Recherche) -> String {
    let mots = recherche.mots_cles.replace('"', "");
    let lieu = recherche.lieu.replace('"', "");
    [mots.trim(), lieu.trim(), recherche.mode.mots_web()]
        .iter()
        .filter(|p| !p.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Mots-clés envoyés à un jeu de données.
#[must_use]
pub fn mots_cles_jeu(recherche: &Recherche) -> String {
    let mots = recherche.mots_cles.trim().to_string();
    match recherche.mode.mot_jeu() {
        Some(m) if !crate::texte::plier(&mots).contains(m) => format!("{mots} {m}"),
        _ => mots,
    }
}

/// Nom du pays pour un code sur deux lettres (lieu « tout le pays » quand le lieu est vide : les jeux
/// LinkedIn et Glassdoor exigent un lieu).
#[must_use]
pub fn lieu_ou_pays(recherche: &Recherche) -> String {
    if !recherche.lieu.trim().is_empty() {
        return recherche.lieu.trim().to_string();
    }
    match recherche.pays.as_str() {
        "FR" => "France",
        "BE" => "Belgique",
        "CH" => "Suisse",
        "LU" => "Luxembourg",
        "CA" => "Canada",
        autre => autre,
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode::Mode;
    use crate::recherche::Fraicheur;

    fn recherche(mode: Mode) -> Recherche {
        Recherche {
            mots_cles: "data \"engineer\"".into(),
            lieu: "Lyon".into(),
            pays: "FR".into(),
            nombre: 10,
            fraicheur: Fraicheur::Toutes,
            contrats: vec![],
            mode,
        }
    }

    #[test]
    fn requete_emploi_sans_operateur() {
        let q = requete(&recherche(Mode::Emploi));
        assert_eq!(q, "data engineer Lyon offre d'emploi");
        assert!(!q.contains("site:") && !q.contains(" OR "));
    }

    #[test]
    fn requete_freelance_vise_des_missions() {
        let q = requete(&recherche(Mode::Freelance));
        assert_eq!(q, "data engineer Lyon mission freelance");
        assert_eq!(
            mots_cles_jeu(&recherche(Mode::Freelance)),
            "data \"engineer\" freelance"
        );
        assert_eq!(mots_cles_jeu(&recherche(Mode::Emploi)), "data \"engineer\"");
    }

    #[test]
    fn lieu_vide_devient_le_pays() {
        let mut r = recherche(Mode::Emploi);
        r.lieu = String::new();
        assert_eq!(lieu_ou_pays(&r), "France");
    }
}
