//! Modèle de base, SANS IA : une lettre honnête à compléter, jamais une lettre « finie » inventée.
//! Seuls l'intitulé, l'entreprise et les compétences que l'offre ET le CV citent tous deux (repérées par
//! règles) sont remplis ; le reste est marqué « [À compléter : …] ». Le CV adapté part du CV d'origine.

use crate::brouillon::{BrouillonPropose, Genre};
use crate::profil::Profil;
use crate::redaction::messages::A_COMPLETER;
use crate::texte::plier;
use crate::vocabulaire::competences_trouvees;

/// Nombre maximal de compétences communes citées.
const MAX_COMMUNES: usize = 6;

/// Auteur affiché d'un brouillon fait sans IA.
pub const AUTEUR_MODELE: &str = "modèle de base (sans IA)";

/// Compétences citées à la fois par l'offre et par le CV (règles, sans IA).
#[must_use]
pub fn competences_communes(texte_offre: &str, cv: &str) -> Vec<&'static str> {
    let cv = plier(cv);
    competences_trouvees(&plier(texte_offre))
        .into_iter()
        .filter(|t| t.present_dans(&cv))
        .map(|t| t.libelle)
        .take(MAX_COMMUNES)
        .collect()
}

/// Lettre et CV de départ pour une offre.
#[must_use]
pub fn lettre_de_base(titre: &str, entreprise: &str, texte_offre: &str, profil: &Profil) -> BrouillonPropose {
    let chez = match entreprise.trim() {
        "" => String::new(),
        e => format!(" chez {e}"),
    };
    let communes = competences_communes(texte_offre, &profil.texte);
    let couverture = if communes.is_empty() {
        format!("{A_COMPLETER} : les points de l'offre que ton CV couvre.]")
    } else {
        format!(
            "Mon CV couvre plusieurs points demandés : {}.",
            communes.join(", ")
        )
    };
    let lettre = format!(
        "Madame, Monsieur,\n\n\
         Votre offre « {titre} »{chez} a retenu mon attention. \
         {A_COMPLETER} : ce que fait l'entreprise et ce que l'offre demande, repris de l'annonce.]\n\n\
         {couverture}\n\n\
         {A_COMPLETER} : une réalisation de ton CV qui répond à ce besoin.]\n\n\
         Je reste à votre disposition pour en parler lors d'un entretien.\n\n\
         Bien cordialement,\n{}",
        profil.nom
    );
    BrouillonPropose {
        genre: Genre::Lettre,
        objet: format!("Candidature — {titre}"),
        lettre,
        cv_adapte: profil.texte.clone(),
        ..BrouillonPropose::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::redaction::faits::faits_non_appuyes;

    #[test]
    fn modele_honnete_et_etiquete() {
        let profil = Profil::depuis_cv("# Inès Garnier\nPython, SQL et Airflow.").expect("CV");
        let offre = "Nous cherchons un développeur Python et Kubernetes.";
        let b = lettre_de_base("Développeur Python", "eXalt", offre, &profil);
        assert!(b.lettre.contains("« Développeur Python » chez eXalt"));
        assert!(b.lettre.contains("points demandés : Python."), "{}", b.lettre);
        assert!(!b.lettre.contains("Kubernetes"));
        assert!(b.lettre.contains(A_COMPLETER));
        assert_eq!(b.cv_adapte, profil.texte);
        assert_eq!(
            faits_non_appuyes(&b.lettre, &[&profil.texte, offre, "eXalt"]),
            vec![]
        );
    }
}
