//! Messages types (mode Freelance) : une bibliothèque que le candidat choisit et édite, adaptée
//! légèrement à chaque cible. Règles du premier contact : le besoin du client d'abord, jamais de prix,
//! court, sans lien ni numéro. Tamis ne poste rien : le candidat copie et colle.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::erreur::ErreurDomaine;
use crate::texte::{couper, plier};

/// Longueur maximale d'un message de premier contact.
pub const MESSAGE_MAX: usize = 600;

/// Marque d'un passage que le candidat (ou son IA) doit encore écrire.
pub const A_COMPLETER: &str = "[À compléter";

/// Usage d'un message type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Usage {
    /// Réponse à une mission publiée.
    ReponseMission,
    /// Prise de contact par le réseau (sans annonce ou par une relation).
    ContactReseau,
    /// Relance après un premier message resté sans réponse.
    Relance,
}

impl Usage {
    /// Libellé affiché.
    #[must_use]
    pub fn libelle(self) -> &'static str {
        match self {
            Usage::ReponseMission => "Réponse à une mission",
            Usage::ContactReseau => "Prise de contact réseau",
            Usage::Relance => "Relance",
        }
    }
}

/// Un message type de la bibliothèque.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeleMessage {
    /// Identifiant court (lettres, chiffres, tirets).
    pub id: String,
    /// Nom choisi par le candidat.
    pub nom: String,
    /// Usage.
    pub usage: Usage,
    /// Objet (si le message part par courriel).
    pub objet: String,
    /// Corps, avec les champs {poste}, {entreprise}, {besoin}, {apport}, {nom}.
    pub corps: String,
}

impl ModeleMessage {
    /// Valide un message type saisi par le candidat.
    pub fn valider(mut self) -> Result<Self, ErreurDomaine> {
        self.id = couper(self.id.trim(), 40);
        self.nom = couper(self.nom.trim(), 80);
        self.objet = couper(self.objet.trim(), 200);
        self.corps = couper(self.corps.trim(), 2000);
        if self.id.is_empty() || !self.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(ErreurDomaine::ChampManquant(
                "identifiant du message type (lettres, chiffres, tirets)",
            ));
        }
        if self.nom.is_empty() || self.corps.is_empty() {
            return Err(ErreurDomaine::ChampManquant("nom et texte du message type"));
        }
        Ok(self)
    }
}

/// Ce qui remplit les champs d'un message type.
#[derive(Debug, Clone, Default)]
pub struct Contexte {
    /// Intitulé de l'offre.
    pub poste: String,
    /// Entreprise.
    pub entreprise: String,
    /// Besoin du client (appréciation), s'il est connu.
    pub besoin: Option<String>,
    /// Apport du candidat (appréciation), s'il est connu.
    pub apport: Option<String>,
    /// Nom du candidat.
    pub nom: String,
}

fn ou_a_completer(valeur: Option<&str>, quoi: &str) -> String {
    match valeur.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => v.to_string(),
        None => format!("{A_COMPLETER} : {quoi}]"),
    }
}

/// Remplit les champs ; un champ inconnu reste visible « [À compléter : …] », jamais inventé.
#[must_use]
pub fn remplir(modele: &ModeleMessage, c: &Contexte) -> String {
    let entreprise = (!c.entreprise.trim().is_empty()).then_some(c.entreprise.as_str());
    modele
        .corps
        .replace(
            "{poste}",
            &ou_a_completer(Some(&c.poste), "l'intitulé de la mission"),
        )
        .replace(
            "{entreprise}",
            &ou_a_completer(entreprise, "le nom de l'entreprise"),
        )
        .replace(
            "{besoin}",
            &ou_a_completer(c.besoin.as_deref(), "le besoin du client, lu dans l'annonce"),
        )
        .replace(
            "{apport}",
            &ou_a_completer(
                c.apport.as_deref(),
                "ce que tu apportes à ce besoin, tiré de ton CV",
            ),
        )
        .replace("{nom}", &ou_a_completer(Some(&c.nom), "ton nom"))
}

/// Bibliothèque de départ (le candidat la modifie à son goût).
#[must_use]
pub fn modeles_par_defaut() -> Vec<ModeleMessage> {
    let m = |id: &str, nom: &str, usage, objet: &str, corps: &str| ModeleMessage {
        id: id.into(),
        nom: nom.into(),
        usage,
        objet: objet.into(),
        corps: corps.into(),
    };
    vec![
        m(
            "reponse-mission",
            "Réponse à une mission",
            Usage::ReponseMission,
            "Votre mission « {poste} »",
            "Bonjour,\n\nVotre mission « {poste} » : {besoin}\n\n{apport}\n\nPouvons-nous en parler 20 minutes en visio ?\n\n{nom}",
        ),
        m(
            "contact-reseau",
            "Prise de contact réseau",
            Usage::ContactReseau,
            "{entreprise} : {poste}",
            "Bonjour,\n\nEn lisant l'annonce « {poste} » de {entreprise}, j'ai retenu ce besoin : {besoin}\n\n{apport}\n\nUn échange de 20 minutes vous conviendrait-il ?\n\n{nom}",
        ),
        m(
            "relance",
            "Relance",
            Usage::Relance,
            "Relance : « {poste} »",
            "Bonjour,\n\nVotre besoin pour « {poste} » est-il toujours d'actualité ? {apport}\n\nJe reste disponible pour un échange de 20 minutes.\n\n{nom}",
        ),
    ]
}

static PRIX: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"\d[\d\s.,]*\s?(?:k\s?)?(?:€|eur\b|euros?\b|\$)|€|\btjm\b|\btarifs?\b|\bprix\b|\bforfaits?\b|\bhonoraires?\b|\bpar jour\b|/\s?jour\b|\bdevis\b|\bremise\b").ok()
});
static LIEN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"https?://|www\.").ok());
static TELEPHONE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?:\+33\s?|\b0)[1-9](?:[\s.-]?\d{2}){4}\b").ok());
static ABSTRAIT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"au coeur de ce besoin|nourrir une contribution|constitue un appui concret|tradu(?:it|ction|ire)",
    )
    .ok()
});

/// Première phrase après la formule d'appel (« Bonjour, »).
fn premiere_phrase(corps: &str) -> String {
    let sans_appel = corps
        .trim()
        .split_once('\n')
        .filter(|(tete, _)| tete.trim().ends_with(',') && tete.chars().count() < 40)
        .map_or(corps.trim(), |(_, reste)| reste.trim());
    sans_appel
        .split(['.', '?', '!', '\n'])
        .next()
        .unwrap_or_default()
        .to_string()
}

/// Problèmes d'un message de premier contact (vide = conforme). Port des règles éditoriales :
/// court, besoin du client d'abord, aucun prix, aucun lien ni numéro dans le corps.
#[must_use]
pub fn problemes_message(corps: &str) -> Vec<String> {
    let mut problemes = Vec::new();
    let texte = corps.trim();
    let n = texte.chars().count();
    if n > MESSAGE_MAX {
        problemes.push(format!("{n} caractères (maximum {MESSAGE_MAX})"));
    }
    let plie = plier(texte);
    let cherche = |motif: &LazyLock<Option<Regex>>, t: &str| motif.as_ref().is_some_and(|r| r.is_match(t));
    if cherche(&PRIX, &plie) {
        problemes.push("prix, tarif ou forfait : jamais au premier contact".into());
    }
    if cherche(&LIEN, &plie) {
        problemes.push("lien dans le message".into());
    }
    if cherche(&TELEPHONE, texte) {
        problemes.push("numéro de téléphone dans le message".into());
    }
    if cherche(&ABSTRAIT, &plie) {
        problemes.push("tournure abstraite ou mention de traduction".into());
    }
    let debut = plier(&premiere_phrase(texte));
    if debut.starts_with("je ")
        || debut.starts_with("j'")
        || debut.starts_with("moi")
        || debut.starts_with("i ")
    {
        problemes.push("le message commence par toi : commence par le besoin du client".into());
    }
    if texte.contains(A_COMPLETER) {
        problemes.push("passages « [À compléter] » restants".into());
    }
    problemes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contexte() -> Contexte {
        Contexte {
            poste: "Développeur Rust".into(),
            entreprise: "Acme".into(),
            besoin: Some("fiabiliser vos traitements de données.".into()),
            apport: None,
            nom: "Inès Garnier".into(),
        }
    }

    #[test]
    fn champs_remplis_et_inconnus_visibles() {
        let texte = remplir(&modeles_par_defaut()[0], &contexte());
        assert!(texte.contains("« Développeur Rust » : fiabiliser"));
        assert!(texte.contains("[À compléter : ce que tu apportes"));
        assert!(problemes_message(&texte)
            .iter()
            .any(|p| p.contains("À compléter")));
    }

    #[test]
    fn modeles_par_defaut_conformes_une_fois_remplis() {
        let mut c = contexte();
        c.apport = Some("J'ai conçu 40 pipelines Airflow en production.".into());
        for m in modeles_par_defaut() {
            let texte = remplir(&m, &c);
            assert_eq!(problemes_message(&texte), Vec::<String>::new(), "{}", m.id);
        }
    }

    #[test]
    fn prix_refuse() {
        for t in [
            "Bonjour,\n\nVotre besoin : X. Mon TJM est de 500 €.",
            "Bonjour,\n\nVotre besoin. Forfait 3 000 euros.",
            "Bonjour,\n\nVotre besoin, 450/jour.",
        ] {
            assert!(problemes_message(t).iter().any(|p| p.contains("prix")), "{t}");
        }
    }

    #[test]
    fn commencer_par_soi_refuse() {
        let p = problemes_message("Bonjour,\n\nJe suis développeuse Python. Votre besoin m'intéresse.");
        assert!(p.iter().any(|x| x.contains("besoin du client")));
        assert!(
            problemes_message("Bonjour,\n\nVous cherchez à fiabiliser vos données. Je l'ai fait.").is_empty()
        );
    }

    #[test]
    fn lien_numero_et_longueur_refuses() {
        let long = format!("Bonjour,\n\nVotre besoin. {}", "a".repeat(700));
        assert!(problemes_message(&long).iter().any(|p| p.contains("maximum")));
        assert!(!problemes_message("Bonjour,\n\nVotre besoin. https://x.fr").is_empty());
        assert!(!problemes_message("Bonjour,\n\nVotre besoin. Appelez le 06 12 34 56 78.").is_empty());
    }

    #[test]
    fn identifiant_de_modele_controle() {
        let mut m = modeles_par_defaut().remove(0);
        m.id = "a b".into();
        assert!(m.valider().is_err());
    }
}
