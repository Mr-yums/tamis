//! Routes des offres et du tableau (actions de l'humain).

use axum::extract::{Path, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tamis_domaine::attributs::attributs;
use tamis_domaine::score::calculer;
use tamis_domaine::{Colonne, Offre};
use tamis_services::Acteur;

use crate::erreur::ResultatHttp;
use crate::Etat;

/// Résumé d'une offre pour une carte du tableau (sans le texte intégral). Le % de match n'existe que
/// s'il y a un CV et une appréciation exigence par exigence derrière.
fn carte(o: &Offre, avec_cv: bool) -> Value {
    let score = o.appreciation.as_ref().and_then(|a| calculer(a, avec_cv));
    let bilan = o.appreciation.as_ref().map(|a| {
        let (ok, manque, doute) = a.bilan();
        json!({"ok": ok, "manque": manque, "a_verifier": doute})
    });
    let regles = |statut| o.extraction.iter().filter(|e| e.statut == statut).count();
    let (regles_ok, sans_cv) = (
        regles(tamis_domaine::Statut::Ok),
        regles(tamis_domaine::Statut::SansCv),
    );
    json!({
        "id": o.id,
        "titre": o.brute.titre,
        "entreprise": o.brute.entreprise,
        "lieu": o.brute.lieu,
        "salaire": o.brute.salaire,
        "colonne": o.colonne.code(),
        "premiere_vue": o.premiere_vue,
        "source": o.brute.source,
        "attributs": attributs(&o.brute),
        "score": score,
        "prefiltre": o.prefiltre,
        "regles": {"total": o.extraction.len(), "ok": regles_ok, "sans_cv": sans_cv},
        "verdict": o.appreciation.as_ref().map(|a| a.verdict),
        "besoin": o.appreciation.as_ref().map(|a| a.besoin.clone()),
        "bilan": bilan,
        "a_brouillon": o.a_brouillon,
        "deplacee_par_humain": o.deplacee_par_humain,
    })
}

/// `GET /api/offres`
pub async fn lister(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    let offres = e.app.tableau.lister(None).await?;
    let avec_cv = e.app.profils.profil().await?.is_some();
    let cartes: Vec<Value> = offres.iter().map(|o| carte(o, avec_cv)).collect();
    Ok(Json(json!({"offres": cartes, "avec_cv": avec_cv})))
}

/// `GET /api/offres/:id`
pub async fn lire(State(e): State<Etat>, Path(id): Path<String>) -> ResultatHttp<Json<Value>> {
    let offre = e.app.tableau.offre(&id).await?;
    let brouillon = e.app.brouillons.lire(&id).await?;
    let avec_cv = e.app.profils.profil().await?.is_some();
    let score = offre.appreciation.as_ref().and_then(|a| calculer(a, avec_cv));
    Ok(Json(json!({
        "offre": offre,
        "brouillon": brouillon,
        "score": score,
        "attributs": attributs(&offre.brute),
    })))
}

/// Corps de `POST /api/offres/:id/colonne`.
#[derive(Deserialize)]
pub struct Deplacement {
    colonne: String,
}

/// `POST /api/offres/:id/colonne`
pub async fn deplacer(
    State(e): State<Etat>,
    Path(id): Path<String>,
    Json(d): Json<Deplacement>,
) -> ResultatHttp<Json<Value>> {
    let colonne = Colonne::depuis_code(&d.colonne).map_err(tamis_services::ErreurService::from)?;
    let o = e.app.tableau.deplacer(&id, colonne, &Acteur::Humain).await?;
    let avec_cv = e.app.profils.profil().await?.is_some();
    Ok(Json(carte(&o, avec_cv)))
}
