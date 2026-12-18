//! Le serveur MCP de bout en bout, sur les vraies offres rejouées.

use std::path::PathBuf;

use serde_json::{json, Value};
use tamis_adaptateurs::connecteurs::ConnecteursReels;
use tamis_adaptateurs::essai::application_en_memoire;
use tamis_mcp::ServeurMcp;
use tamis_services::collecte::DemandeCollecte;
use tamis_services::reglages::Secours;
use tamis_services::Acteur;

async fn serveur() -> ServeurMcp {
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let (app, _) = application_en_memoire(
        ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json")),
        Secours::default(),
        1.5,
    )
    .expect("application");
    let cv = std::fs::read_to_string(exemples.join("cv-ines-garnier.md")).expect("CV");
    app.profils
        .importer_cv(&cv, &Acteur::Humain)
        .await
        .expect("import");
    app.collecte
        .collecter(DemandeCollecte::default(), &Acteur::Systeme)
        .await
        .expect("collecte");
    ServeurMcp::new(app)
}

async fn appel(s: &ServeurMcp, outil: &str, args: Value) -> (bool, String) {
    let r = s
        .traiter(json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": outil, "arguments": args}}))
        .await
        .expect("réponse");
    let erreur = r["result"]["isError"].as_bool().expect("isError");
    (
        erreur,
        r["result"]["content"][0]["text"]
            .as_str()
            .expect("texte")
            .to_string(),
    )
}

/// GARDE — ne pas supprimer : protège « rien n'est envoyé ». Voir AGENTS.md.
#[tokio::test]
async fn garde_initialisation_et_outils_sans_envoi() {
    let s = serveur().await;
    let init = s
        .traiter(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {"protocolVersion": "2025-06-18", "clientInfo": {"name": "Claude"}}}))
        .await
        .expect("réponse");
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert!(init["result"]["instructions"]
        .as_str()
        .expect("règles")
        .contains("citation"));
    assert!(s
        .traiter(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
        .await
        .is_none());
    let liste = s
        .traiter(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}))
        .await
        .expect("liste");
    let noms: Vec<&str> = liste["result"]["tools"]
        .as_array()
        .expect("outils")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(noms.len(), 19);
    assert!(noms.iter().all(|n| !n.contains("envoyer") && !n.contains("send")));
    // La suppression d'un document reste humaine : aucun outil de suppression.
    assert!(noms
        .iter()
        .all(|n| !n.contains("supprimer") && !n.contains("delete")));
}

/// GARDE — ne pas supprimer : protège « rien n'est envoyé ». Voir AGENTS.md.
#[tokio::test]
async fn garde_l_agent_ne_marque_jamais_envoyee() {
    let s = serveur().await;
    let (erreur, texte) = appel(
        &s,
        "deplacer_carte",
        json!({"offre_id": "glassdoor-1010316693229", "colonne": "envoyee"}),
    )
    .await;
    assert!(erreur);
    assert!(texte.contains("seul le candidat"));
}

/// GARDE — ne pas supprimer : protège la porte des citations. Voir AGENTS.md.
#[tokio::test]
async fn garde_citation_inventee_corrigee_par_la_porte() {
    let s = serveur().await;
    let (erreur, texte) = appel(
        &s,
        "enregistrer_appreciation",
        json!({
            "offre_id": "glassdoor-1010316693229",
            "besoin": "Automatiser les flux de données hospitalières.",
            "apport": "Pipelines Airflow + dbt.",
            "exigences": [
                {"libelle": "Python", "citation_offre": "Expertise en programmation Python et/ou R, SQL",
                 "citation_cv": "Langages : Python (5 ans), SQL (PostgreSQL), Bash.", "statut": "ok", "central": true},
                {"libelle": "Rust", "citation_offre": "Maîtrise de Rust obligatoire",
                 "statut": "manque", "central": true}
            ]
        }),
    )
    .await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert_eq!(
        v["verdict"], "a_verifier",
        "un ✖ sur une citation inventée ne doit pas écarter"
    );
    assert_eq!(v["alertes_de_la_porte"].as_array().expect("alertes").len(), 1);
}

/// GARDE — ne pas supprimer : protège « rien n'est envoyé ». Voir AGENTS.md.
#[tokio::test]
async fn garde_brouillon_puis_depot_sans_envoi() {
    let s = serveur().await;
    let (erreur, texte) = appel(&s, "enregistrer_brouillon", lettre_ciril("")).await;
    assert!(!erreur, "{texte}");
    let (erreur, texte) = appel(
        &s,
        "deposer_brouillon_gmail",
        json!({"offre_id": "glassdoor-1010345803504"}),
    )
    .await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert_eq!(v["envoye"], false);
    assert_eq!(v["boite_reelle"], false);
}

/// Lettre Emploi pour Ciril GROUP : nomme l'entreprise, cite l'offre, chaque fait vient du CV.
fn lettre_ciril(ajout: &str) -> Value {
    json!({
        "offre_id": "glassdoor-1010345803504",
        "objet": "Candidature — Data Engineer",
        "lettre": format!("Madame, Monsieur,\n\nCiril GROUP cherche un profil capable d’intervenir sur toute la chaîne de valeur de la donnée. Chez Lumen Analytics, j'ai conçu 40 pipelines de données Airflow.{ajout}\n\nInès Garnier"),
        "cv_adapte": "# Inès Garnier\nData Engineer — Lumen Analytics, Lyon",
        "citations_offre": ["nous recherchons un profil capable d’intervenir sur toute la chaîne de valeur de la donnée"],
        "appuis": [{"phrase": "j'ai conçu 40 pipelines de données Airflow",
                    "citation_cv": "Conception et maintenance de 40 pipelines de données Airflow"}]
    })
}

/// GARDE — ne pas supprimer : protège la vérification de la rédaction. Voir AGENTS.md.
#[tokio::test]
async fn garde_affirmation_inventee_refusee_puis_brouillon_gmail_par_l_ia() {
    let s = serveur().await;
    let (erreur, texte) = appel(
        &s,
        "enregistrer_brouillon",
        lettre_ciril(" Experte Python certifiée depuis 17 ans chez Google."),
    )
    .await;
    assert!(erreur, "une affirmation inventée doit être refusée");
    assert!(texte.contains("« 17 »") && texte.contains("« Google »"), "{texte}");
    let (_, offre) = appel(&s, "lire_offre", json!({"offre_id": "glassdoor-1010345803504"})).await;
    assert!(offre.contains("\"brouillon\": null"), "rien n'est enregistré après un refus");
    let (erreur, texte) = appel(&s, "enregistrer_brouillon", lettre_ciril("")).await;
    assert!(!erreur, "{texte}");
    let (erreur, texte) = appel(&s, "preparer_brouillon_gmail", json!({"offre_id": "glassdoor-1010345803504"})).await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert_eq!(v["brouillon"]["fichier_cv"], "CV-Inès-Garnier.pdf");
    assert!(v["brouillon"]["corps"].as_str().expect("corps").contains("Ciril GROUP"));
    assert_eq!(v["envoye"], false);
    let (erreur, texte) = appel(&s, "piece_jointe_cv", json!({"offre_id": "glassdoor-1010345803504", "mode": "base64"})).await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert!(v["contenu_base64"].as_str().expect("base64").starts_with("JVBERi0")); // « %PDF- »
    let (erreur, texte) = appel(
        &s,
        "confirmer_brouillon_gmail",
        json!({"offre_id": "glassdoor-1010345803504", "cv_joint": false}),
    )
    .await;
    assert!(!erreur, "{texte}");
    assert!(texte.contains("CV à joindre"), "{texte}");
    let (_, texte) = appel(&s, "preparer_brouillon_gmail", json!({"offre_id": "glassdoor-1010345803504"})).await;
    assert!(texte.contains("ne le recrée pas"), "{texte}");
    let (_, offre) = appel(&s, "lire_offre", json!({"offre_id": "glassdoor-1010345803504"})).await;
    assert!(offre.contains("\"colonne\": \"brouillon_pret\""));
}

/// GARDE — ne pas supprimer : protège la vérification de la rédaction. Voir AGENTS.md.
#[tokio::test]
async fn garde_message_freelance_besoin_d_abord_sans_prix() {
    let s = serveur().await;
    let (erreur, texte) = appel(&s, "lister_messages_types", json!({"offre_id": "glassdoor-1010345803504"})).await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert_eq!(v["messages_types"].as_array().expect("liste").len(), 3);
    assert!(v["messages_types"][0]["apercu"].as_str().expect("aperçu").contains("Data Engineer"));
    let message = |corps: &str| json!({
        "offre_id": "glassdoor-1010345803504", "genre": "message", "modele": "reponse-mission",
        "objet": "Votre mission Data Engineer", "lettre": corps,
        "citations_offre": ["transformer les données brutes en informations fiables et exploitables"]
    });
    let (erreur, texte) = appel(&s, "enregistrer_brouillon", message(
        "Bonjour,\n\nJe suis Data Engineer. Mon TJM est de 550 €.")).await;
    assert!(erreur);
    assert!(texte.contains("prix") && texte.contains("besoin du client"), "{texte}");
    let (erreur, texte) = appel(&s, "enregistrer_brouillon", message(
        "Bonjour,\n\nVous voulez transformer les données brutes en informations fiables et exploitables. Chez Lumen Analytics, j'ai conçu 40 pipelines de données Airflow.\n\nPouvons-nous en parler 20 minutes ?")).await;
    assert!(!erreur, "{texte}");
    assert!(texte.contains("\"genre\": \"message\""));
}

#[tokio::test]
async fn collecte_demo_avec_criteres_par_l_agent() {
    let s = serveur().await;
    let (erreur, texte) = appel(
        &s,
        "collecter",
        json!({"mots_cles": "data", "lieu": "Lyon", "nombre": 5, "source": "demo"}),
    )
    .await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert!(v["rapport"]["trouvees"].as_u64().expect("trouvées") <= 5);
    assert_eq!(v["rapport"]["criteres"]["mots_cles"], "data");
}

/// GARDE — ne pas supprimer : protège le plafond de crédits. Voir AGENTS.md.
#[tokio::test]
async fn garde_l_agent_ne_collecte_pas_sans_accord_puis_reste_sous_le_plafond() {
    let exemples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
    let mut connecteurs = ConnecteursReels::demonstration(exemples.join("snapshot-glassdoor-lyon-20.json"));
    // Aucun serveur n'écoute ici : si le refus n'avait pas lieu AVANT l'appel, l'erreur serait réseau.
    connecteurs.api_brightdata = "http://127.0.0.1:9".into();
    let secours = Secours {
        brightdata_cle: Some(tamis_adaptateurs::Secret::new("cle-de-test-0123456789")),
        ..Secours::default()
    };
    let (app, _) = application_en_memoire(connecteurs, secours, 1.5).expect("application");
    let s = ServeurMcp::new(app.clone());
    let args = json!({"mots_cles": "data", "lieu": "Lyon", "nombre": 50, "sources": ["linkedin", "indeed"]});
    let (erreur, texte) = appel(&s, "collecter", args.clone()).await;
    assert!(erreur);
    assert!(texte.contains("sans ton accord"), "{texte}");
    // L'humain autorise l'agent, avec un plafond de 60 crédits : 2 × 50 dépasse.
    let plafonds = tamis_services::reglages::Plafonds {
        credits_mois: 60,
        agent_sans_confirmation: true,
        ..tamis_services::reglages::Plafonds::default()
    };
    app.reglages
        .changer_plafonds(plafonds, &tamis_services::Acteur::Humain)
        .await
        .expect("plafonds");
    let (erreur, texte) = appel(&s, "collecter", args.clone()).await;
    assert!(erreur);
    assert!(
        texte.contains("jusqu'à 100 crédits") && texte.contains("il en reste 60"),
        "{texte}"
    );
    let (erreur, texte) = appel(&s, "estimer_collecte", args).await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert_eq!(v["estimation"]["credits_max"], 100);
    assert_eq!(
        v["estimation"]["detail"][0]["detail"],
        "1 crédit par offre livrée"
    );
}

#[tokio::test]
async fn l_agent_complete_la_fiche_sans_ecraser_le_candidat() {
    let s = serveur().await;
    let (erreur, texte) = appel(
        &s,
        "proposer_profil",
        json!({"champs": {"titre": "Data Engineer"}, "listes": {"competences": ["Python", "Kubernetes"]}}),
    )
    .await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert_eq!(v["fiche"]["titre"]["origine"], "agent");
    assert_eq!(v["absentes_du_cv"], json!(["Compétences : Kubernetes"]));
    let (erreur, texte) = appel(&s, "proposer_profil", json!({"champs": {"salaire": "x"}})).await;
    assert!(erreur, "{texte}");
}

#[tokio::test]
async fn documents_lisibles_par_l_agent() {
    let s = serveur().await;
    let (erreur, texte) = appel(&s, "lister_documents", json!({"type": "cv_base"})).await;
    assert!(!erreur, "{texte}");
    assert!(texte.contains("cv-base-1"));
    let (erreur, texte) = appel(&s, "lire_document", json!({"document_id": "cv-base-1"})).await;
    assert!(!erreur, "{texte}");
    assert!(texte.contains("Inès Garnier"));
}

#[tokio::test]
async fn alternatives_partiel_et_pourcentage_rendus_a_l_agent() {
    let s = serveur().await;
    let (erreur, texte) = appel(
        &s,
        "enregistrer_appreciation",
        json!({
            "offre_id": "glassdoor-1010316693229",
            "besoin": "Automatiser les flux de données hospitalières.",
            "apport": "Pipelines de données en Python.",
            "exigences": [
                {"libelle": "Python", "citation_offre": "Expertise en programmation Python et/ou R, SQL",
                 "citation_cv": "Langages : Python (5 ans), SQL (PostgreSQL), Bash.", "statut": "ok", "central": true},
                {"libelle": "R", "citation_offre": "Expertise en programmation Python et/ou R, SQL",
                 "statut": "manque", "central": true},
                {"libelle": "Kubernetes", "citation_offre": "Expertise en programmation Python et/ou R, SQL",
                 "citation_cv": "Expert Kubernetes depuis 10 ans", "statut": "partiel", "central": false,
                 "obligatoire": false}
            ]
        }),
    )
    .await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    let exigences = v["exigences"].as_array().expect("exigences");
    assert_eq!(
        exigences.len(),
        2,
        "R est une autre option de Python, pas un manque"
    );
    assert_eq!(exigences[0]["alternatives"][0], "R");
    // La preuve inventée du CV est refusée par la porte : l'exigence passe « à vérifier ».
    assert_eq!(exigences[1]["statut"], "a_verifier");
    assert_eq!(v["citations_refusees"].as_array().expect("refus").len(), 1);
    // Cœur (Python, rempli) seul tranché → 100 % ; Kubernetes à vérifier à part : fourchette 60–100
    // (cœur 60 %, reste 40 %).
    assert_eq!(v["match"]["pourcentage"], 100);
    assert_eq!(v["match"]["a_verifier"], 1);
    assert_eq!(v["match"]["fourchette"], json!([60, 100]));
    let (_, liste) = appel(&s, "lister_offres", json!({"limite": 200})).await;
    let l: Value = serde_json::from_str(&liste).expect("JSON");
    let carte = l["offres"]
        .as_array()
        .expect("offres")
        .iter()
        .find(|o| o["id"] == "glassdoor-1010316693229")
        .expect("offre");
    assert_eq!(carte["match"]["pourcentage"], 100);
}

/// Une offre écartée par le pré-filtre (critères du candidat) reste écartée après une appréciation
/// « à vérifier » (vu à l'essai réel n° 7 : une page de liste remontait dans « À lire »).
#[tokio::test]
async fn ecartee_par_le_prefiltre_reste_ecartee() {
    let s = serveur().await;
    let (_, liste) = appel(&s, "lister_offres", json!({"colonne": "ecartees"})).await;
    let l: Value = serde_json::from_str(&liste).expect("JSON");
    let id = l["offres"][0]["id"]
        .as_str()
        .expect("une offre écartée")
        .to_string();
    let (_, offre) = appel(&s, "lire_offre", json!({"offre_id": id})).await;
    let o: Value = serde_json::from_str(&offre).expect("JSON");
    let debut: String = o["texte"].as_str().expect("texte").chars().take(40).collect();
    let (erreur, texte) = appel(
        &s,
        "enregistrer_appreciation",
        json!({"offre_id": id, "besoin": "b", "apport": "a", "exigences": [
            {"libelle": "x", "citation_offre": debut.trim(), "statut": "a_verifier", "central": true}
        ]}),
    )
    .await;
    assert!(!erreur, "{texte}");
    let v: Value = serde_json::from_str(&texte).expect("JSON");
    assert_eq!(v["colonne"], "ecartees");
}
