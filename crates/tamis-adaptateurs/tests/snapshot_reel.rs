//! Recette sur les VRAIES données : les 20 offres Glassdoor collectées
//! par Bright Data (snapshot payé, rejoué) et le CV fictif d'exemple.

use std::path::PathBuf;

use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_adaptateurs::sources::RejeuFichier;
use tamis_domaine::extraction::extraire;
use tamis_domaine::texte::est_cite;
use tamis_domaine::{Colonne, Profil, Statut};
use tamis_services::collecte::DemandeCollecte;
use tamis_services::ports::SourceOffres;
use tamis_services::reglages::Secours;
use tamis_services::Acteur;

fn exemples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples")
}

fn profil() -> Profil {
    let cv = std::fs::read_to_string(exemples().join("cv-ines-garnier.md")).expect("CV d'exemple présent");
    Profil::depuis_cv(&cv).expect("CV valide")
}

#[tokio::test]
async fn les_vingt_offres_ont_un_texte_et_des_exigences() {
    let source = RejeuFichier::new(exemples().join("snapshot-glassdoor-lyon-20.json"));
    let lot = source.collecter(None).await.expect("snapshot lisible");
    assert_eq!(lot.enregistrements, 20);
    assert_eq!(lot.offres.len(), 20, "illisibles : {:?}", lot.illisibles);
    let profil = profil();
    for offre in &lot.offres {
        assert!(
            offre.texte.len() > 500,
            "texte trop court pour « {} »",
            offre.titre
        );
        let exigences = extraire(&offre.texte, Some(&profil));
        assert!(
            !exigences.is_empty(),
            "aucune exigence extraite pour « {} »",
            offre.titre
        );
        for e in &exigences {
            assert!(
                est_cite(&e.citation_offre, &offre.texte),
                "citation offre absente : {}",
                e.citation_offre
            );
            if e.statut == Statut::Ok {
                assert!(
                    est_cite(&e.citation_cv, &profil.texte),
                    "citation CV absente : {}",
                    e.citation_cv
                );
            }
        }
    }
}

#[tokio::test]
async fn collecte_complete_et_compteur() {
    let (app, _) = application_en_memoire(
        ConnecteursReels::demonstration(exemples().join("snapshot-glassdoor-lyon-20.json")),
        Secours::default(),
        1.5,
    )
    .expect("application");
    app.profils
        .importer_cv(&profil().texte, &Acteur::Humain)
        .await
        .expect("import du CV");
    let rapport = app
        .collecte
        .collecter(DemandeCollecte::default(), &Acteur::Humain)
        .await
        .expect("collecte réussie");
    assert_eq!(
        (rapport.trouvees, rapport.nouvelles, rapport.sans_texte),
        (20, 20, 0)
    );
    let c = app.compteurs.compteur().await.expect("compteur");
    assert_eq!(c.offres_trouvees, 20);
    assert_eq!(c.nouvelles_du_jour, 20);
    // Rejeu : aucun coût nouveau, mais le coût d'origine du snapshot est affiché à part.
    assert!(c.cout_estime_usd.abs() < 1e-9);
    assert!((c.cout_origine_rejeu_usd.expect("coût d'origine") - 0.03).abs() < 1e-9);
    assert!(!c.collecte_reelle, "la démo seule n'est pas une collecte réelle (bandeau « démo »)");
    // Deuxième rejeu : rien de nouveau.
    let rapport = app
        .collecte
        .collecter(DemandeCollecte::default(), &Acteur::Humain)
        .await
        .expect("collecte réussie");
    assert_eq!(rapport.nouvelles, 0);
    let gardees_prefiltre = app
        .tableau
        .lister(Some(Colonne::ALire))
        .await
        .expect("liste")
        .len();
    let ecartees = app
        .tableau
        .lister(Some(Colonne::Ecartees))
        .await
        .expect("liste")
        .len();
    assert_eq!(gardees_prefiltre + ecartees, 20);
    let titres: Vec<String> = app
        .tableau
        .lister(Some(Colonne::Ecartees))
        .await
        .expect("liste")
        .into_iter()
        .map(|o| o.brute.titre)
        .collect();
    assert!(titres.iter().any(|t| t.contains("Agression Source Froide")));
    assert!(titres.iter().any(|t| t.contains("Zephyr")));
}

#[tokio::test]
async fn champ_texte_absent_est_une_erreur_visible() {
    let brut = std::fs::read_to_string(exemples().join("snapshot-glassdoor-lyon-20.json")).expect("snapshot");
    let mut v: serde_json::Value = serde_json::from_str(&brut).expect("JSON");
    for o in v.as_array_mut().expect("tableau") {
        if let Some(objet) = o.as_object_mut() {
            objet.remove("job_overview");
        }
    }
    let dossier = tempfile::tempdir().expect("dossier temporaire");
    let chemin = dossier.path().join("sans-texte.json");
    std::fs::write(&chemin, v.to_string()).expect("écriture");
    let (app, _) = application_en_memoire(ConnecteursReels::demonstration(chemin), Secours::default(), 1.5)
        .expect("application");
    let erreur = app
        .collecte
        .collecter(DemandeCollecte::default(), &Acteur::Humain)
        .await
        .expect_err("doit échouer, jamais « OK »");
    assert!(
        erreur.to_string().contains("aucune offre exploitable"),
        "{erreur}"
    );
    let historique = app.collectes().await.expect("historique");
    assert!(!historique[0].reussie);
    assert_eq!(historique[0].sans_texte, 20);
}
