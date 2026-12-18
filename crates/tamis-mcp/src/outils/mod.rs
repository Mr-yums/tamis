//! Outils MCP : définitions (schémas) et aiguillage des appels.
//! Lecture dans `lecture.rs`, écriture dans `ecriture.rs`. Aucun outil d'envoi n'existe.

mod collecte;
mod ecriture;
mod lecture;
mod redaction;
mod schemas;

use serde_json::{json, Value};
use tamis_services::{Acteur, Application, ErreurService};

pub use schemas::definitions;

/// Résultat d'outil réussi : JSON lisible en texte.
fn succes(valeur: &Value) -> Value {
    let texte = serde_json::to_string_pretty(valeur).unwrap_or_else(|_| valeur.to_string());
    json!({"content": [{"type": "text", "text": texte}], "isError": false})
}

/// Résultat d'outil en échec : message clair pour l'agent.
fn echec(message: &str) -> Value {
    json!({"content": [{"type": "text", "text": message}], "isError": true})
}

/// Lit un argument texte obligatoire.
pub(crate) fn texte<'a>(args: &'a Value, cle: &str) -> Result<&'a str, ErreurService> {
    args.get(cle)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| ErreurService::Refus(format!("argument « {cle} » manquant")))
}

/// Appelle un outil par son nom.
pub async fn appeler(app: &Application, acteur: &Acteur, nom: &str, args: &Value) -> Value {
    let r = match nom {
        "lister_offres" => lecture::lister_offres(app, args).await,
        "lire_offre" => lecture::lire_offre(app, args).await,
        "lire_profil" => lecture::lire_profil(app).await,
        "compteur" => lecture::compteur(app).await,
        "lire_regles" => Ok(json!({"regles": crate::REGLES})),
        "enregistrer_appreciation" => ecriture::enregistrer_appreciation(app, acteur, args).await,
        "deplacer_carte" => ecriture::deplacer_carte(app, acteur, args).await,
        "enregistrer_brouillon" => ecriture::enregistrer_brouillon(app, acteur, args).await,
        "deposer_brouillon_gmail" => ecriture::deposer_brouillon_gmail(app, acteur, args).await,
        "estimer_collecte" => collecte::estimer_collecte(app, args).await,
        "collecter" => collecte::collecter(app, acteur, args).await,
        "lister_recherches" => collecte::lister_recherches(app).await,
        "lister_documents" => collecte::lister_documents(app, args).await,
        "lire_document" => collecte::lire_document(app, args).await,
        "proposer_profil" => ecriture::proposer_profil(app, acteur, args).await,
        "lister_messages_types" => redaction::lister_messages_types(app, args).await,
        "preparer_brouillon_gmail" => redaction::preparer_brouillon_gmail(app, args).await,
        "piece_jointe_cv" => redaction::piece_jointe_cv(app, args).await,
        "confirmer_brouillon_gmail" => redaction::confirmer_brouillon_gmail(app, acteur, args).await,
        _ => return echec("outil inconnu"),
    };
    match r {
        Ok(v) => succes(&v),
        Err(e) => echec(&e.to_string()),
    }
}
