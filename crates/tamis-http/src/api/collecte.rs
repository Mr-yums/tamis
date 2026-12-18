//! Routes de collecte : estimation avant lancement, lancement (confirmation du coût pour un appel
//! payant), recherches enregistrées.

use axum::extract::{Path, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use tamis_domaine::{Contrat, Mode, Recherche};
use tamis_services::collecte::{ChoixSource, DemandeCollecte};
use tamis_services::Acteur;

use crate::erreur::ResultatHttp;
use crate::Etat;

/// Ce que le panneau « Nouvelle collecte » doit savoir pour s'afficher.
pub async fn options(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    let reglages = e.app.reglages.etat().await?;
    let plafonds = e.app.reglages.plafonds().await?;
    let mode = e.app.profils.criteres().await?.mode;
    let modes: Vec<Value> = Mode::TOUS
        .iter()
        .map(|m| json!({"code": m, "libelle": m.libelle()}))
        .collect();
    let contrats: Vec<Value> = Contrat::TOUS
        .iter()
        .map(|c| json!({"code": c, "libelle": c.libelle()}))
        .collect();
    Ok(Json(json!({
        "brightdata": reglages["configure"]["brightdata"],
        "recherche_web": reglages["configure"]["recherche_web"],
        "credits": reglages["credits"],
        "sources": reglages["sources"],
        "mode": mode,
        "modes": modes,
        "agent_sans_confirmation": plafonds.agent_sans_confirmation,
        "en_cours": e.app.collecte.en_cours(),
        "plafond_offres": plafonds.offres,
        "plafond_agent_usd": plafonds.agent_usd,
        "tarif_pour_mille_usd": e.app.collecte.tarif(),
        "contrats": contrats,
        "filtres": {
            "a_la_source_brightdata": ["mots-clés", "lieu (sinon tout le pays)", "pays", "nombre d'offres"],
            "a_la_source_web": ["mots-clés", "lieu", "pays (moteur de recherche)", "nombre d'annonces lues"],
            "apres_coup": ["type de contrat (lu dans le texte de l'offre)"],
            "demo_local": ["mots-clés", "lieu", "nombre d'offres", "type de contrat"],
            "indisponibles": {
                "rayon": "aucune source ne permet de chercher dans un rayon autour d'une ville",
                "fraicheur": "les sources ne donnent pas de date de publication fiable, Tamis ne la devine pas",
            },
        },
    })))
}

/// Corps d'une estimation.
#[derive(Deserialize)]
pub struct DemandeEstimation {
    recherche: Option<Recherche>,
    #[serde(default)]
    source: ChoixSource,
    #[serde(default)]
    sources: Vec<ChoixSource>,
}

/// `POST /api/collecte/estimation`
pub async fn estimer(State(e): State<Etat>, Json(d): Json<DemandeEstimation>) -> ResultatHttp<Json<Value>> {
    let demande = DemandeCollecte {
        source: d.source,
        sources: d.sources,
        ..DemandeCollecte::default()
    };
    let est = e
        .app
        .collecte
        .estimer(d.recherche.as_ref(), &demande.sources_effectives())
        .await?;
    Ok(Json(json!({"estimation": est})))
}

/// `POST /api/collecte`
pub async fn collecter(State(e): State<Etat>, Json(d): Json<DemandeCollecte>) -> ResultatHttp<Json<Value>> {
    let r = e.app.collecte.collecter(d, &Acteur::Humain).await?;
    Ok(Json(json!({"rapport": r})))
}

/// `GET /api/recherches`
pub async fn recherches(State(e): State<Etat>) -> ResultatHttp<Json<Value>> {
    Ok(Json(json!({"recherches": e.app.recherches.lister().await?})))
}

/// Corps d'un enregistrement de recherche.
#[derive(Deserialize)]
pub struct NouvelleRecherche {
    nom: String,
    recherche: Recherche,
}

/// `POST /api/recherches`
pub async fn enregistrer(
    State(e): State<Etat>,
    Json(n): Json<NouvelleRecherche>,
) -> ResultatHttp<Json<Value>> {
    let plafond = e.app.reglages.plafonds().await?.offres;
    let recherche = n
        .recherche
        .valider(plafond)
        .map_err(tamis_services::ErreurService::from)?;
    let r = e.app.recherches.enregistrer(&n.nom, recherche).await?;
    Ok(Json(json!({"recherche": r})))
}

/// `DELETE /api/recherches/:id`
pub async fn supprimer(State(e): State<Etat>, Path(id): Path<String>) -> ResultatHttp<Json<Value>> {
    e.app.recherches.supprimer(&id).await?;
    Ok(Json(json!({"supprimee": id})))
}
