//! Outils MCP de collecte (mêmes critères que le panneau « Nouvelle collecte », plafond de coût de
//! l'agent) et de lecture des documents. Aucun outil de suppression : elle reste humaine.

use serde_json::{json, Value};
use tamis_domaine::Recherche;
use tamis_services::collecte::{ChoixSource, DemandeCollecte};
use tamis_services::{Acteur, Application, ErreurService};

use super::texte;

fn lire<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, ErreurService> {
    serde_json::from_value(v).map_err(|e| ErreurService::Refus(format!("arguments invalides : {e}")))
}

/// Demande construite depuis les arguments : critères explicites ou recherche enregistrée.
async fn demande(app: &Application, args: &Value) -> Result<DemandeCollecte, ErreurService> {
    let source: ChoixSource = lire(args.get("source").cloned().unwrap_or(json!("demo")))?;
    let sources: Vec<ChoixSource> = lire(args.get("sources").cloned().unwrap_or(json!([])))?;
    let (recherche, recherche_id) = match args.get("recherche_id").and_then(Value::as_str) {
        Some(id) => (
            Some(app.recherches.lire(id).await?.recherche),
            Some(id.to_string()),
        ),
        None => {
            let mut criteres = args.clone();
            if let Some(o) = criteres.as_object_mut() {
                o.retain(|k, _| {
                    matches!(
                        k.as_str(),
                        "mots_cles" | "lieu" | "pays" | "nombre" | "contrats" | "mode"
                    )
                });
                // Sans mode explicite, celui choisi par le candidat dans son profil.
                if !o.contains_key("mode") {
                    o.insert("mode".into(), json!(app.profils.criteres().await?.mode));
                }
            }
            (Some(lire::<Recherche>(criteres)?), None)
        }
    };
    Ok(DemandeCollecte {
        recherche,
        source,
        sources,
        confirmer_cout: args
            .get("confirmer_cout")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        recherche_id,
    })
}

pub(super) async fn estimer_collecte(app: &Application, args: &Value) -> Result<Value, ErreurService> {
    let d = demande(app, args).await?;
    let e = app
        .collecte
        .estimer(d.recherche.as_ref(), &d.sources_effectives())
        .await?;
    Ok(json!({"estimation": e}))
}

pub(super) async fn collecter(
    app: &Application,
    acteur: &Acteur,
    args: &Value,
) -> Result<Value, ErreurService> {
    let d = demande(app, args).await?;
    let r = app.collecte.collecter(d, acteur).await?;
    Ok(json!({"rapport": r}))
}

pub(super) async fn lister_recherches(app: &Application) -> Result<Value, ErreurService> {
    Ok(json!({"recherches": app.recherches.lister().await?}))
}

pub(super) async fn lister_documents(app: &Application, args: &Value) -> Result<Value, ErreurService> {
    let genre = args.get("type").and_then(Value::as_str);
    let docs: Vec<Value> = app
        .documents
        .lister()
        .await?
        .into_iter()
        .map(|d| json!(d))
        .filter(|d| genre.is_none_or(|g| d["genre"] == g))
        .collect();
    Ok(json!({"documents": docs}))
}

pub(super) async fn lire_document(app: &Application, args: &Value) -> Result<Value, ErreurService> {
    app.documents.lire(texte(args, "document_id")?).await
}
