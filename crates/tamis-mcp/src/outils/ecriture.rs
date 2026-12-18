//! Outils MCP d'écriture. Ils passent par les mêmes services (et donc
//! les mêmes portes) que l'interface.

use serde_json::{json, Value};
use tamis_domaine::{AppreciationProposee, BrouillonPropose, Colonne};
use tamis_services::{Acteur, Application, ErreurService};

use super::texte;

fn lire<T: serde::de::DeserializeOwned>(args: &Value) -> Result<T, ErreurService> {
    serde_json::from_value(args.clone())
        .map_err(|e| ErreurService::Refus(format!("arguments invalides : {e}")))
}

pub(super) async fn enregistrer_appreciation(
    app: &Application,
    acteur: &Acteur,
    args: &Value,
) -> Result<Value, ErreurService> {
    let id = texte(args, "offre_id")?;
    let mut sans_id = args.clone();
    if let Some(o) = sans_id.as_object_mut() {
        o.remove("offre_id");
    }
    let proposee: AppreciationProposee = lire(&sans_id)?;
    let a = app.appreciations.enregistrer(id, &proposee, acteur).await?;
    let offre = app.tableau.offre(id).await?;
    let (ok, manque, doute) = a.bilan();
    let refusees: Vec<&String> = a.alertes.iter().filter(|x| x.contains("introuvable")).collect();
    Ok(json!({
        "verdict": a.verdict,
        "bilan": {"ok": ok, "partiel": a.exigences.iter().filter(|e| e.statut == tamis_domaine::Statut::Partiel).count(), "manque": manque, "a_verifier": doute},
        "match": super::lecture::match_offre(&offre, true),
        "citations_refusees": refusees,
        "alertes_de_la_porte": a.alertes,
        "colonne": offre.colonne.code(),
        "exigences": a.exigences,
    }))
}

pub(super) async fn deplacer_carte(
    app: &Application,
    acteur: &Acteur,
    args: &Value,
) -> Result<Value, ErreurService> {
    let id = texte(args, "offre_id")?;
    let colonne = Colonne::depuis_code(texte(args, "colonne")?)?;
    let o = app.tableau.deplacer(id, colonne, acteur).await?;
    Ok(json!({"offre_id": o.id, "colonne": o.colonne.code()}))
}

pub(super) async fn enregistrer_brouillon(
    app: &Application,
    acteur: &Acteur,
    args: &Value,
) -> Result<Value, ErreurService> {
    let id = texte(args, "offre_id")?;
    let mut sans_id = args.clone();
    if let Some(o) = sans_id.as_object_mut() {
        o.remove("offre_id");
    }
    let propose: BrouillonPropose = lire(&sans_id)?;
    let b = app.brouillons.enregistrer(id, propose, acteur).await?;
    Ok(json!({
        "offre_id": b.offre_id,
        "genre": b.contenu.genre,
        "porte": "acceptée : citations de l'offre et preuves du CV retrouvées, aucun fait non appuyé",
        "alertes": b.alertes,
        "colonne": "brouillon_pret",
        "suite": "Le candidat relit dans Tamis. Pour Gmail : preparer_brouillon_gmail.",
    }))
}

pub(super) async fn deposer_brouillon_gmail(
    app: &Application,
    acteur: &Acteur,
    args: &Value,
) -> Result<Value, ErreurService> {
    let id = texte(args, "offre_id")?;
    let b = app.brouillons.deposer(id, acteur, false).await?;
    let (boite, reelle) = app.brouillons.boite().await?;
    Ok(json!({
        "depose": true,
        "dossier": b.dossier,
        "boite": boite,
        "boite_reelle": reelle,
        "envoye": false,
        "rappel": "Rien n'a été envoyé : le candidat relit et envoie lui-même depuis sa messagerie."
    }))
}

pub(super) async fn proposer_profil(
    app: &Application,
    acteur: &Acteur,
    args: &Value,
) -> Result<Value, ErreurService> {
    let proposition: tamis_domaine::PropositionFiche = lire(args)?;
    let fiche = app.profils.proposer_fiche(&proposition, acteur).await?;
    Ok(json!({
        "fiche": fiche,
        "a_completer": fiche.a_completer(),
        "absentes_du_cv": fiche.hors_cv(),
        "rappel": "Le candidat relit et corrige la fiche dans Tamis ; ses saisies ne sont jamais remplacées.",
    }))
}
