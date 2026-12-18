//! La porte de la rédaction : une lettre ou un message rédigé par un agent ne passe que si ce qu'il dit
//! de l'offre est cité mot pour mot de l'offre, et ce qu'il dit du candidat est appuyé par le CV.
//! Pour un agent, chaque problème est un REFUS (il réécrit) ; pour le candidat, une alerte (il décide).

use crate::brouillon::{BrouillonPropose, Genre};
use crate::redaction::faits::faits_non_appuyes;
use crate::redaction::messages::{problemes_message, A_COMPLETER};
use crate::texte::{est_cite, plier};

/// Ce contre quoi un brouillon est vérifié.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    /// CV d'origine (texte intégral).
    pub cv: &'a str,
    /// Texte de l'offre (la page lue).
    pub offre: &'a str,
    /// Entreprise de l'offre (vide si inconnue).
    pub entreprise: &'a str,
    /// Intitulé de l'offre.
    pub titre: &'a str,
}

/// Résultat du contrôle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Controle {
    /// Problèmes du texte (refus pour un agent, alertes pour le candidat).
    pub problemes: Vec<String>,
    /// Consignes propres à l'agent (citations à fournir) : jamais montrées au candidat.
    pub consignes: Vec<String>,
    /// Citations de l'offre retrouvées.
    pub citations_verifiees: usize,
}

impl Controle {
    /// Vrai si rien ne bloque un agent.
    #[must_use]
    pub fn accepte(&self) -> bool {
        self.problemes.is_empty() && self.consignes.is_empty()
    }

    /// Tout ce qui bloque un agent.
    #[must_use]
    pub fn refus(&self) -> Vec<String> {
        self.consignes.iter().chain(&self.problemes).cloned().collect()
    }
}

fn extrait(texte: &str) -> String {
    let court: String = texte.chars().take(80).collect();
    if court.chars().count() < texte.chars().count() {
        format!("{court}…")
    } else {
        court
    }
}

fn citations(b: &BrouillonPropose, s: &Sources, c: &mut Controle) {
    for citation in &b.citations_offre {
        if est_cite(citation, s.offre) {
            c.citations_verifiees += 1;
        } else {
            c.problemes.push(format!(
                "Citation introuvable dans l'offre : « {} ».",
                extrait(citation)
            ));
        }
    }
}

fn appuis(b: &BrouillonPropose, s: &Sources, c: &mut Controle) {
    for a in &b.appuis {
        if !est_cite(&a.phrase, &b.lettre) {
            c.problemes.push(format!(
                "Appui : la phrase « {} » n'est pas dans le texte.",
                extrait(&a.phrase)
            ));
        }
        if !est_cite(&a.citation_cv, s.cv) {
            c.problemes.push(format!(
                "Preuve introuvable dans le CV : « {} ».",
                extrait(&a.citation_cv)
            ));
        }
    }
}

fn lettre(b: &BrouillonPropose, s: &Sources, c: &mut Controle) {
    if c.citations_verifiees == 0 {
        c.consignes.push(
            "La lettre doit répondre à l'offre : donne au moins un passage de l'offre (ce qu'elle demande \
             ou ce que fait l'entreprise) dans citations_offre, copié mot pour mot."
                .into(),
        );
    }
    let entreprise = s.entreprise.trim();
    if !entreprise.is_empty() && !plier(&b.lettre).contains(&plier(entreprise)) {
        c.problemes
            .push(format!("La lettre ne nomme pas l'entreprise « {entreprise} »."));
    }
    for f in faits_non_appuyes(&b.lettre, &[s.cv, s.offre]) {
        c.problemes
            .push(format!("Lettre : {}", f.phrase("du CV et de l'offre")));
    }
}

fn message(b: &BrouillonPropose, s: &Sources, c: &mut Controle) {
    if c.citations_verifiees == 0 {
        c.consignes.push(
            "Le message part du besoin du client : donne le passage de l'offre qui l'exprime dans \
             citations_offre, copié mot pour mot."
                .into(),
        );
    }
    c.problemes.extend(
        problemes_message(&b.lettre)
            .into_iter()
            .map(|p| format!("Message : {p}.")),
    );
    for f in faits_non_appuyes(&b.lettre, &[s.cv, s.offre]) {
        c.problemes
            .push(format!("Message : {}", f.phrase("du CV et de l'offre")));
    }
}

/// Vérifie un brouillon proposé contre le CV et l'offre.
#[must_use]
pub fn controler(b: &BrouillonPropose, s: &Sources) -> Controle {
    let mut c = Controle::default();
    citations(b, s, &mut c);
    appuis(b, s, &mut c);
    match b.genre {
        Genre::Lettre => lettre(b, s, &mut c),
        Genre::Message => message(b, s, &mut c),
    }
    if !b.cv_adapte.is_empty() {
        for f in faits_non_appuyes(&b.cv_adapte, &[s.cv, s.entreprise, s.titre]) {
            c.problemes
                .push(format!("CV adapté : {}", f.phrase("du CV d'origine")));
        }
    }
    if b.genre == Genre::Lettre && (b.lettre.contains(A_COMPLETER) || b.cv_adapte.contains(A_COMPLETER)) {
        c.problemes.push("Passages « [À compléter] » restants.".into());
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brouillon::Appui;

    const CV: &str = "# Inès Garnier\nDéveloppeuse Python — 5 ans d'expérience\n- Conception et maintenance de 40 pipelines de données Airflow.\n- Cloud : AWS (S3, Glue, Lambda).";
    const OFFRE: &str = "eXalt accompagne ses clients dans leur transformation. Nous recherchons un développeur Python. Vous maîtrisez un cloud (AWS, GCP ou Azure).";

    fn sources() -> Sources<'static> {
        Sources {
            cv: CV,
            offre: OFFRE,
            entreprise: "eXalt",
            titre: "Développeur·se Python",
        }
    }

    fn lettre_juste() -> BrouillonPropose {
        BrouillonPropose {
            objet: "Candidature".into(),
            lettre: "Madame, Monsieur,\n\neXalt accompagne ses clients dans leur transformation et cherche un développeur Python. \
                     J'ai conçu 40 pipelines de données Airflow et je travaille sur AWS.\n\nInès Garnier"
                .into(),
            cv_adapte: CV.into(),
            citations_offre: vec!["Nous recherchons un développeur Python".into()],
            appuis: vec![Appui {
                phrase: "J'ai conçu 40 pipelines de données Airflow".into(),
                citation_cv: "Conception et maintenance de 40 pipelines de données Airflow".into(),
            }],
            ..BrouillonPropose::default()
        }
    }

    #[test]
    fn lettre_appuyee_acceptee() {
        let c = controler(&lettre_juste(), &sources());
        assert!(c.accepte(), "{:?}", c.problemes);
        assert_eq!(c.citations_verifiees, 1);
    }

    /// GARDE — ne pas supprimer : protège la vérification de la rédaction. Voir AGENTS.md.
    #[test]
    fn garde_affirmation_inventee_refusee() {
        let mut b = lettre_juste();
        b.lettre
            .push_str("\nExperte Python certifiée depuis 12 ans chez Google.");
        let c = controler(&b, &sources());
        assert!(!c.accepte());
        assert!(
            c.problemes.iter().any(|p| p.contains("« 12 »")),
            "{:?}",
            c.problemes
        );
        assert!(c.problemes.iter().any(|p| p.contains("« Google »")));
    }

    /// GARDE — ne pas supprimer : protège la vérification de la rédaction. Voir AGENTS.md.
    #[test]
    fn garde_preuve_et_citation_inventees_refusees() {
        let mut b = lettre_juste();
        b.citations_offre = vec!["Maîtrise de Java et Spring Boot obligatoire".into()];
        b.appuis[0].citation_cv = "Experte Python certifiée".into();
        let c = controler(&b, &sources());
        assert!(c.problemes.iter().any(|p| p.contains("introuvable dans l'offre")));
        assert!(c.problemes.iter().any(|p| p.contains("introuvable dans le CV")));
        assert!(c.consignes.iter().any(|p| p.contains("au moins un passage")));
    }

    #[test]
    fn entreprise_absente_refusee() {
        let mut b = lettre_juste();
        b.lettre = b.lettre.replace("eXalt", "Votre société");
        assert!(controler(&b, &sources())
            .problemes
            .iter()
            .any(|p| p.contains("ne nomme pas")));
    }

    /// GARDE — ne pas supprimer : protège la vérification de la rédaction. Voir AGENTS.md.
    #[test]
    fn garde_cv_adapte_invente_refuse() {
        let mut b = lettre_juste();
        b.cv_adapte.push_str("\n- Kubernetes en production chez Thales.");
        let c = controler(&b, &sources());
        assert!(c
            .problemes
            .iter()
            .any(|p| p.starts_with("CV adapté") && p.contains("Thales")));
    }

    /// GARDE — ne pas supprimer : protège la vérification de la rédaction. Voir AGENTS.md.
    #[test]
    fn garde_message_freelance_controle() {
        let mut b = BrouillonPropose {
            genre: Genre::Message,
            objet: "Votre mission".into(),
            lettre: "Bonjour,\n\nVous recherchez un développeur Python pour vos clients. J'ai conçu 40 pipelines de données Airflow.\n\nPouvons-nous en parler 20 minutes ?".into(),
            citations_offre: vec!["Nous recherchons un développeur Python".into()],
            ..BrouillonPropose::default()
        };
        assert!(
            controler(&b, &sources()).accepte(),
            "{:?}",
            controler(&b, &sources()).problemes
        );
        b.lettre.push_str(" Mon TJM : 550 €.");
        let c = controler(&b, &sources());
        assert!(c.problemes.iter().any(|p| p.contains("prix")));
    }
}
