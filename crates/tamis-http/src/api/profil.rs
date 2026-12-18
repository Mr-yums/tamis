//! Routes du profil (import du CV) et des critères.

use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tamis_domaine::fiche::{CHAMPS, LISTES};
use tamis_domaine::{Criteres, FicheProfil, Mode, PropositionFiche};
use tamis_services::Acteur;

use crate::erreur::ResultatHttp;
use crate::Etat;

/// `GET /api/profil`
pub async fn lire(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    let profil = e.app.profils.profil().await?;
    let criteres = e.app.profils.criteres().await?;
    let competences: Vec<&str> = profil
        .as_ref()
        .map(|p| p.competences().iter().map(|t| t.libelle).collect())
        .unwrap_or_default();
    let fiche = e.app.profils.fiche().await?;
    let a_completer = fiche.as_ref().map(FicheProfil::a_completer).unwrap_or_default();
    let hors_cv = fiche.as_ref().map(FicheProfil::hors_cv).unwrap_or_default();
    Ok(Json(json!({
        "profil": profil,
        "criteres": criteres,
        "competences": competences,
        "fiche": fiche,
        "a_completer": a_completer,
        "hors_cv": hors_cv,
        "champs": CHAMPS.iter().map(|(code, libelle)| json!({"code": code, "libelle": libelle})).collect::<Vec<_>>(),
        "listes": LISTES.iter().map(|(code, libelle)| json!({"code": code, "libelle": libelle})).collect::<Vec<_>>(),
    })))
}

/// `PUT /api/profil/fiche` : corrections de l'utilisateur.
pub async fn fiche(State(e): State<Etat>, Json(p): Json<PropositionFiche>) -> ResultatHttp<Json<Value>> {
    let f = e.app.profils.corriger_fiche(&p, &Acteur::Humain).await?;
    Ok(Json(
        json!({"fiche": f, "a_completer": f.a_completer(), "hors_cv": f.hors_cv()}),
    ))
}

/// Corps de `PUT /api/profil/mode`.
#[derive(Deserialize)]
pub struct ChoixMode {
    mode: Mode,
}

/// `PUT /api/profil/mode` : emploi ou freelance.
pub async fn mode(State(e): State<Etat>, Json(c): Json<ChoixMode>) -> ResultatHttp<Json<Value>> {
    let m = e.app.profils.changer_mode(c.mode, &Acteur::Humain).await?;
    Ok(Json(json!({"mode": m})))
}

/// Corps de `PUT /api/profil`.
#[derive(Deserialize)]
pub struct Import {
    texte: String,
}

/// `PUT /api/profil`
pub async fn importer(State(e): State<Etat>, Json(i): Json<Import>) -> ResultatHttp<Json<Value>> {
    let p = e.app.profils.importer_cv(&i.texte, &Acteur::Humain).await?;
    Ok(Json(json!({"profil": p})))
}

/// `PUT /api/criteres`
pub async fn criteres(State(e): State<Etat>, Json(c): Json<Criteres>) -> ResultatHttp<Json<Value>> {
    let c = e.app.profils.changer_criteres(c, &Acteur::Humain).await?;
    Ok(Json(json!({"criteres": c})))
}
