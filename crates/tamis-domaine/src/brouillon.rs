//! Brouillon de candidature : CV adapté + lettre courte (Emploi) ou message de prise de contact
//! (Freelance). Tamis ne l'envoie JAMAIS : il est copié par le candidat, créé dans Gmail par son IA ou
//! déposé dans le dossier Brouillons de sa boîte.

use serde::{Deserialize, Serialize};

use crate::erreur::ErreurDomaine;
use crate::profil::Profil;
use crate::texte::{couper, plier};
use crate::vocabulaire::competences_trouvees;

/// Longueur au-delà de laquelle la lettre n'est plus « courte ».
pub const LETTRE_COURTE: usize = 1800;

/// Genre de brouillon : lettre + CV adapté (Emploi) ou message court (Freelance).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Genre {
    /// Lettre de motivation + CV adapté, adaptés à l'entreprise et à l'offre.
    #[default]
    Lettre,
    /// Message de prise de contact tiré d'un message type (le CV adapté est facultatif).
    Message,
}

/// Une phrase de la lettre et le passage du CV qui la prouve (vérifiés par la porte).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appui {
    /// Phrase (ou fragment) recopiée de la lettre.
    pub phrase: String,
    /// Passage du CV, copié mot pour mot.
    pub citation_cv: String,
}

/// Comment le brouillon est arrivé dans Gmail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoieGmail {
    /// Déposé par Tamis en IMAP (option avancée).
    Imap,
    /// Créé par l'IA du candidat avec son connecteur Gmail, CV joint.
    IaAvecCv,
    /// Créé par l'IA du candidat, CV à glisser à la main.
    IaSansCv,
    /// Ouvert dans Gmail depuis Tamis et enregistré par le candidat.
    Manuelle,
}

impl VoieGmail {
    /// Libellé du dossier affiché.
    #[must_use]
    pub fn libelle(self) -> &'static str {
        match self {
            VoieGmail::Imap => "Brouillons (dépôt IMAP)",
            VoieGmail::IaAvecCv => "Gmail › Brouillons (créé par ton IA, CV joint)",
            VoieGmail::IaSansCv => "Gmail › Brouillons (créé par ton IA, CV à joindre)",
            VoieGmail::Manuelle => "Gmail › Brouillons (ouvert depuis Tamis)",
        }
    }
}

/// Brouillon proposé (par l'agent ou édité par l'humain).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BrouillonPropose {
    /// Lettre (Emploi) ou message (Freelance).
    #[serde(default)]
    pub genre: Genre,
    /// Message type de départ (Freelance).
    #[serde(default)]
    pub modele: Option<String>,
    /// Objet du courriel.
    pub objet: String,
    /// Adresse du recruteur si l'offre en donne une.
    #[serde(default)]
    pub destinataire: Option<String>,
    /// Lettre courte : besoin de l'entreprise → apport du candidat.
    pub lettre: String,
    /// CV adapté à l'offre (texte ou markdown) ; facultatif pour un message.
    #[serde(default)]
    pub cv_adapte: String,
    /// Passages de l'offre auxquels la lettre répond, copiés mot pour mot (vérifiés).
    #[serde(default)]
    pub citations_offre: Vec<String>,
    /// Phrases de la lettre et leurs preuves dans le CV (vérifiées).
    #[serde(default)]
    pub appuis: Vec<Appui>,
}

/// Brouillon enregistré.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Brouillon {
    /// Offre concernée.
    pub offre_id: String,
    /// Contenu.
    #[serde(flatten)]
    pub contenu: BrouillonPropose,
    /// Alertes de contrôle (compétence absente du CV d'origine, lettre longue…).
    pub alertes: Vec<String>,
    /// Auteur (« agent : … » ou « humain »).
    pub auteur: String,
    /// Dernière modification (RFC 3339).
    pub maj: String,
    /// Date du dépôt dans le dossier Brouillons de la boîte, si fait.
    pub depose_le: Option<String>,
    /// Dossier de dépôt (ex. « [Gmail]/Brouillons »).
    pub dossier: Option<String>,
    /// Voie par laquelle le brouillon est arrivé dans Gmail.
    #[serde(default)]
    pub voie: Option<VoieGmail>,
}

impl BrouillonPropose {
    /// Valide les champs obligatoires et nettoie les longueurs.
    pub fn valider(mut self) -> Result<Self, ErreurDomaine> {
        self.objet = couper(self.objet.trim(), 200);
        self.lettre = couper(self.lettre.trim(), 8000);
        self.cv_adapte = couper(self.cv_adapte.trim(), 20000);
        self.modele = self.modele.map(|m| couper(m.trim(), 80)).filter(|m| !m.is_empty());
        self.citations_offre = self
            .citations_offre
            .iter()
            .map(|c| couper(c.trim(), 600))
            .filter(|c| !c.is_empty())
            .take(12)
            .collect();
        self.appuis.truncate(12);
        self.destinataire = self
            .destinataire
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty());
        if self.objet.is_empty() || self.lettre.is_empty() {
            return Err(ErreurDomaine::ChampManquant("objet et texte"));
        }
        if self.genre == Genre::Lettre && self.cv_adapte.is_empty() {
            return Err(ErreurDomaine::ChampManquant("objet, lettre et CV adapté"));
        }
        if let Some(d) = &self.destinataire {
            if !d.contains('@') || d.contains(char::is_whitespace) || d.contains(['\r', '\n']) {
                return Err(ErreurDomaine::ChampManquant("adresse du destinataire valide"));
            }
        }
        Ok(self)
    }

    /// Contrôle anti-invention : toute compétence citée dans le brouillon doit figurer dans le CV
    /// d'origine. Renvoie des alertes lisibles (rien n'est bloqué : l'humain relit).
    #[must_use]
    pub fn controler(&self, profil: &Profil) -> Vec<String> {
        let mut alertes = absentes(&format!("{}\n{}", self.cv_adapte, self.lettre), profil);
        if self.genre == Genre::Lettre {
            alertes.extend(longueur(&self.lettre));
        }
        alertes
    }

    /// Alertes propres au CV adapté.
    #[must_use]
    pub fn alertes_cv(&self, profil: &Profil) -> Vec<String> {
        absentes(&self.cv_adapte, profil)
    }

    /// Alertes propres à la lettre.
    #[must_use]
    pub fn alertes_lettre(&self, profil: &Profil) -> Vec<String> {
        let mut alertes = absentes(&self.lettre, profil);
        alertes.extend(longueur(&self.lettre));
        alertes
    }
}

/// Compétences du vocabulaire citées dans `texte` mais absentes du CV d'origine.
pub(crate) fn absentes(texte: &str, profil: &Profil) -> Vec<String> {
    let cv = plier(&profil.texte);
    competences_trouvees(&plier(texte))
        .into_iter()
        .filter(|t| !t.present_dans(&cv))
        .map(|t| {
            format!(
                "« {} » n'apparaît pas dans le CV d'origine : à vérifier.",
                t.libelle
            )
        })
        .collect()
}

fn longueur(lettre: &str) -> Option<String> {
    (lettre.chars().count() > LETTRE_COURTE)
        .then(|| "Lettre longue : viser moins de 1 800 caractères.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn propose(cv: &str) -> BrouillonPropose {
        BrouillonPropose {
            objet: "Candidature".into(),
            lettre: "Bonjour, je fais du Python.".into(),
            cv_adapte: cv.into(),
            ..BrouillonPropose::default()
        }
    }

    #[test]
    fn competence_inventee_signalee() {
        let profil = Profil::depuis_cv("Camille\nPython et SQL").expect("CV valide");
        let alertes = propose("Python, Kubernetes").controler(&profil);
        assert_eq!(alertes.len(), 1);
        assert!(alertes[0].contains("Kubernetes"));
    }

    #[test]
    fn message_sans_cv_accepte_lettre_sans_cv_refusee() {
        let mut p = propose("");
        assert!(p.clone().valider().is_err());
        p.genre = Genre::Message;
        assert!(p.valider().is_ok());
    }

    #[test]
    fn ancien_brouillon_relu_en_lettre() {
        let p: BrouillonPropose =
            serde_json::from_str(r#"{"objet":"o","lettre":"l","cv_adapte":"c"}"#).expect("lisible");
        assert_eq!(p.genre, Genre::Lettre);
        assert!(p.appuis.is_empty());
    }

    #[test]
    fn destinataire_invalide_refuse() {
        let mut p = propose("Python");
        p.destinataire = Some("pas une adresse".into());
        assert!(p.valider().is_err());
    }
}
