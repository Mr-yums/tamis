//! Outils MCP de la rédaction : messages types (Freelance) et voie Gmail par l'IA du candidat
//! (paquet du brouillon, CV en pièce jointe, confirmation). Aucun outil n'envoie quoi que ce soit.

use base64::Engine as _;
use serde_json::{json, Value};
use tamis_domaine::redaction::remplir;
use tamis_domaine::VoieGmail;
use tamis_services::{Acteur, Application, ErreurService};

use super::texte;

pub(super) async fn lister_messages_types(app: &Application, args: &Value) -> Result<Value, ErreurService> {
    let modeles = app.redaction.messages_types().await?;
    let contexte = match args.get("offre_id").and_then(Value::as_str) {
        Some(id) => Some(app.redaction.contexte(id).await?),
        None => None,
    };
    let liste: Vec<Value> = modeles
        .iter()
        .map(|m| {
            let mut v = json!({"id": m.id, "nom": m.nom, "usage": m.usage, "usage_libelle": m.usage.libelle(),
                               "objet": m.objet, "corps": m.corps});
            if let Some(c) = &contexte {
                v["apercu"] = json!(remplir(m, c));
            }
            v
        })
        .collect();
    Ok(json!({
        "messages_types": liste,
        "rappel": "Choisis le message type qui correspond (ou celui que le candidat t'indique), adapte-le légèrement à la cible : le besoin du client d'abord, jamais de prix, 600 caractères au plus, sans lien ni numéro. Enregistre-le avec enregistrer_brouillon (genre « message », modele = id). Tamis ne poste rien : le candidat copie et colle.",
    }))
}

pub(super) async fn preparer_brouillon_gmail(
    app: &Application,
    args: &Value,
) -> Result<Value, ErreurService> {
    let id = texte(args, "offre_id")?;
    let p = app.brouillons.paquet_gmail(id).await?;
    let mut consignes = vec![
        "Avec ton outil Gmail (connecteur officiel du candidat), crée un BROUILLON, jamais un envoi : destinataire = « destinataire » (vide s'il est absent : le candidat le complétera), objet = « objet », corps = « corps » en texte brut, sans le réécrire.".to_string(),
    ];
    if let Some(f) = &p.fichier_cv {
        consignes.push(format!(
            "Pièce jointe « {f} » : appelle piece_jointe_cv ; Tamis écrit le PDF dans un fichier local et te rend « piece_jointe » (content = référence sha256:<empreinte>:<chemin>, filename, mimeType) à passer TEL QUEL à ton outil de brouillon. Ne recopie jamais de base64. Une pièce jointe par référence exige un destinataire : sans « destinataire », demande l'adresse au candidat, n'en invente jamais. Si ton outil ne prend pas de pièce jointe ou de référence de fichier, crée le brouillon sans et dis au candidat de glisser son CV dedans (bouton « Télécharger le CV (PDF) » de l'onglet Brouillon de Tamis)."
        ));
    }
    consignes.push("Ensuite, appelle confirmer_brouillon_gmail : cv_joint = true seulement si la réponse de ton outil Gmail montre la pièce jointe, sinon false (« CV à joindre »). Dis au candidat que rien n'est parti : il relit et envoie lui-même depuis Gmail.".into());
    if p.deja_dans_gmail.is_some() {
        consignes.insert(0, "Ce brouillon est déjà dans Gmail : ne le recrée pas, sauf si le candidat te le demande expressément (sinon il y aurait un doublon).".into());
    }
    Ok(json!({"brouillon": p, "consignes": consignes, "envoye": false}))
}

/// Consigne rendue avec le CV exporté : joindre par référence, jamais recopier le contenu.
const CONSIGNE_REFERENCE: &str = "Joins le CV PAR RÉFÉRENCE DE FICHIER : dans ton outil de brouillon Gmail, mets « piece_jointe.content » (sha256:<empreinte>:<chemin>) tel quel comme contenu de la pièce jointe, « filename » et « mimeType » tels quels. Ne tape jamais le contenu du fichier ni du base64. Ensuite, regarde la réponse de ton outil : cv_joint = true seulement si elle montre la pièce jointe (nom, taille) ; sinon, confirmer_brouillon_gmail avec cv_joint = false et dis au candidat « CV à joindre ». Une pièce jointe par référence exige un destinataire (to, cc ou bcc, adresse simple) : sans destinataire, l'outil Gmail refuse l'appel. Si l'offre n'en donne pas, demande l'adresse au candidat ; n'en invente jamais. Sans adresse, ou si ton outil ne connaît pas les références de fichier, crée le brouillon sans pièce jointe (cv_joint = false).";

pub(super) async fn piece_jointe_cv(app: &Application, args: &Value) -> Result<Value, ErreurService> {
    let id = texte(args, "offre_id")?;
    let format = args.get("format").and_then(Value::as_str).unwrap_or("pdf");
    if args.get("mode").and_then(Value::as_str) == Some("base64") {
        let pj = app.brouillons.piece_jointe(id, format).await?;
        return Ok(json!({
            "nom": pj.nom,
            "mime": pj.mime,
            "taille_octets": pj.octets.len(),
            "contenu_base64": base64::engine::general_purpose::STANDARD.encode(&pj.octets),
            "attention": "Déconseillé : recopier ce base64 à la main l'altère (le PDF devient illisible). Préfère le mode « fichier » (par défaut) et la référence de fichier.",
        }));
    }
    let cv = app.export_cv.exporter(id, format).await?;
    Ok(json!({
        "nom": cv.nom,
        "mime": cv.mime,
        "chemin": cv.fichier.chemin,
        "sha256": cv.fichier.sha256,
        "taille_octets": cv.fichier.taille_octets,
        "reference": cv.reference,
        "piece_jointe": {"content": cv.reference, "filename": cv.nom, "mimeType": cv.mime},
        "consigne": CONSIGNE_REFERENCE,
    }))
}

pub(super) async fn confirmer_brouillon_gmail(
    app: &Application,
    acteur: &Acteur,
    args: &Value,
) -> Result<Value, ErreurService> {
    let id = texte(args, "offre_id")?;
    let joint = args.get("cv_joint").and_then(Value::as_bool).unwrap_or(false);
    let voie = if joint {
        VoieGmail::IaAvecCv
    } else {
        VoieGmail::IaSansCv
    };
    let b = app.brouillons.confirmer_gmail(id, acteur, voie).await?;
    let rappel = if joint {
        "Rien n'a été envoyé : le candidat relit le brouillon dans Gmail et l'envoie lui-même."
    } else {
        "Rien n'a été envoyé. Le CV n'est pas joint : le candidat le télécharge depuis Tamis (onglet Brouillon) et le glisse dans le brouillon avant d'envoyer."
    };
    Ok(
        json!({"offre_id": id, "dossier": b.dossier, "colonne": "brouillon_pret", "envoye": false, "rappel": rappel}),
    )
}
