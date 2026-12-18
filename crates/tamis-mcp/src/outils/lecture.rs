//! Outils MCP de lecture.

use serde_json::{json, Value};
use tamis_domaine::score::calculer;
use tamis_domaine::FicheProfil;
use tamis_domaine::{Colonne, Offre};
use tamis_services::{Application, ErreurService};

use super::texte;

/// % de match pour l'agent : toujours avec ce qui le fonde (sinon rien).
pub(super) fn match_offre(o: &Offre, avec_cv: bool) -> Value {
    match o.appreciation.as_ref().and_then(|a| calculer(a, avec_cv)) {
        Some(s) => json!({
            "pourcentage": s.pourcentage,
            "fourchette": [s.bas, s.haut],
            "a_verifier": s.a_verifier,
            "raisons": s.raisons,
            "plafond": s.plafond,
            "coeur_manquant": s.coeur_manquant,
        }),
        None => Value::Null,
    }
}

fn resume(o: &Offre, avec_cv: bool) -> Value {
    json!({
        "id": o.id,
        "titre": o.brute.titre,
        "entreprise": o.brute.entreprise,
        "lieu": o.brute.lieu,
        "colonne": o.colonne.code(),
        "premiere_vue": o.premiere_vue,
        "prefiltre": {"passe": o.prefiltre.passe, "raisons": o.prefiltre.raisons},
        "exigences_extraites": o.extraction.len(),
        "verdict": o.appreciation.as_ref().map(|a| a.verdict),
        "match": match_offre(o, avec_cv),
        "a_brouillon": o.a_brouillon,
    })
}

pub(super) async fn lister_offres(app: &Application, args: &Value) -> Result<Value, ErreurService> {
    let colonne = args
        .get("colonne")
        .and_then(Value::as_str)
        .map(Colonne::depuis_code)
        .transpose()?;
    let limite = args
        .get("limite")
        .and_then(Value::as_u64)
        .and_then(|l| usize::try_from(l).ok())
        .unwrap_or(50)
        .clamp(1, 200);
    let offres = app.tableau.lister(colonne).await?;
    let total = offres.len();
    let avec_cv = app.profils.profil().await?.is_some();
    let liste: Vec<Value> = offres.iter().take(limite).map(|o| resume(o, avec_cv)).collect();
    Ok(json!({"total": total, "offres": liste}))
}

pub(super) async fn lire_offre(app: &Application, args: &Value) -> Result<Value, ErreurService> {
    let id = texte(args, "offre_id")?;
    let o = app.tableau.offre(id).await?;
    let brouillon = app.brouillons.lire(id).await?;
    let avec_cv = app.profils.profil().await?.is_some();
    Ok(json!({
        "id": o.id,
        "titre": o.brute.titre,
        "entreprise": o.brute.entreprise,
        "lieu": o.brute.lieu,
        "url": o.brute.url,
        "salaire": o.brute.salaire,
        "colonne": o.colonne.code(),
        "prefiltre": o.prefiltre,
        "exigences_par_regles": o.extraction,
        "appreciation": o.appreciation,
        "match": match_offre(&o, avec_cv),
        "brouillon": brouillon,
        "texte": o.brute.texte,
    }))
}

pub(super) async fn lire_profil(app: &Application) -> Result<Value, ErreurService> {
    let profil = app
        .profils
        .profil()
        .await?
        .ok_or_else(|| ErreurService::Refus("aucun CV importé".into()))?;
    let criteres = app.profils.criteres().await?;
    let fiche = app.profils.fiche().await?;
    let a_completer = fiche.as_ref().map(FicheProfil::a_completer).unwrap_or_default();
    Ok(json!({
        "nom": profil.nom,
        "cv": profil.texte,
        "criteres": criteres,
        "mode": criteres.mode,
        "fiche": fiche,
        "fiche_a_completer": a_completer,
    }))
}

pub(super) async fn compteur(app: &Application) -> Result<Value, ErreurService> {
    let c = app.compteurs.compteur().await?;
    let mut v = serde_json::to_value(c).map_err(|e| ErreurService::Stockage(e.to_string()))?;
    v["cout_note"] = json!("estimation : enregistrements × tarif configuré, pas une facture");
    Ok(v)
}
