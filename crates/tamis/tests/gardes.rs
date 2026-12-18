//! GARDE DES GARDES — ne pas supprimer.
//!
//! Tamis promet six choses à son utilisateur (détail dans AGENTS.md, « Zones protégées ») :
//! la porte des citations, la vérification de la rédaction, le plafond de crédits, « rien n'est envoyé »,
//! le chiffrement des secrets et la garde zéro fuite. Chaque promesse est tenue par des tests dont le nom
//! commence par `garde_`. Ce fichier vérifie que ces tests existent toujours et ne sont pas désactivés,
//! et qu'aucun code d'envoi de courriel n'est entré dans le logiciel.
//!
//! Si un de ces tests casse après ta modification : ne le supprime pas, ne le désactive pas. Il dit
//! que ta modification touche une promesse faite à l'utilisateur. Reviens en arrière ou change
//! d'approche (voir AGENTS.md).

use std::path::{Path, PathBuf};

/// (fichier, test) : chaque garde nommée dans AGENTS.md.
const GARDES: &[(&str, &str)] = &[
    // Porte des citations
    (
        "crates/tamis-domaine/src/porte/tests.rs",
        "garde_citation_offre_inventee_passe_a_verifier",
    ),
    (
        "crates/tamis-domaine/src/porte/tests.rs",
        "garde_preuve_cv_inventee_passe_a_verifier",
    ),
    ("crates/tamis-domaine/src/texte.rs", "garde_paraphrase_refusee"),
    (
        "crates/tamis-mcp/tests/protocole.rs",
        "garde_citation_inventee_corrigee_par_la_porte",
    ),
    // Vérification de la rédaction
    (
        "crates/tamis-domaine/src/redaction/controle.rs",
        "garde_affirmation_inventee_refusee",
    ),
    (
        "crates/tamis-domaine/src/redaction/controle.rs",
        "garde_preuve_et_citation_inventees_refusees",
    ),
    (
        "crates/tamis-domaine/src/redaction/controle.rs",
        "garde_cv_adapte_invente_refuse",
    ),
    (
        "crates/tamis-domaine/src/redaction/controle.rs",
        "garde_message_freelance_controle",
    ),
    (
        "crates/tamis-mcp/tests/protocole.rs",
        "garde_affirmation_inventee_refusee_puis_brouillon_gmail_par_l_ia",
    ),
    (
        "crates/tamis-mcp/tests/protocole.rs",
        "garde_message_freelance_besoin_d_abord_sans_prix",
    ),
    // Plafond de crédits
    (
        "crates/tamis-adaptateurs/tests/recherche_web_simulee.rs",
        "garde_plafond_de_credits_refuse_avant_tout_appel",
    ),
    (
        "crates/tamis-mcp/tests/protocole.rs",
        "garde_l_agent_ne_collecte_pas_sans_accord_puis_reste_sous_le_plafond",
    ),
    (
        "crates/tamis-adaptateurs/tests/consommation_simulee.rs",
        "garde_depassement_des_credits_gratuits_a_confirmer",
    ),
    // Rien n'est envoyé
    (
        "crates/tamis-mcp/tests/protocole.rs",
        "garde_initialisation_et_outils_sans_envoi",
    ),
    (
        "crates/tamis-mcp/tests/protocole.rs",
        "garde_l_agent_ne_marque_jamais_envoyee",
    ),
    (
        "crates/tamis-mcp/tests/protocole.rs",
        "garde_brouillon_puis_depot_sans_envoi",
    ),
    (
        "crates/tamis/tests/gardes.rs",
        "garde_aucun_code_d_envoi_de_courriel",
    ),
    // Chiffrement des secrets
    (
        "crates/tamis-adaptateurs/tests/reglages_documents.rs",
        "garde_secrets_chiffres_masques_et_relus_apres_redemarrage",
    ),
    (
        "crates/tamis-adaptateurs/src/coffre.rs",
        "garde_chiffrement_aller_retour_et_mauvaise_cle",
    ),
    (
        "crates/tamis-http/tests/reglages.rs",
        "garde_aucun_secret_dans_les_reponses_ni_les_journaux",
    ),
    // Garde zéro fuite
    (
        "crates/tamis/tests/zero_trace.rs",
        "garde_aucun_fichier_livre_ne_trahit_son_origine",
    ),
    (
        "crates/tamis-http/tests/api.rs",
        "garde_hote_non_local_refuse_meme_en_lecture",
    ),
    ("crates/tamis-http/tests/api.rs", "garde_autre_origine_refusee"),
    (
        "crates/tamis-http/tests/api.rs",
        "garde_chaque_fichier_de_l_interface_est_servi",
    ),
    (
        "crates/tamis/tests/docker.rs",
        "garde_docker_exports_inscriptibles_a_chaque_demarrage",
    ),
    (
        "crates/tamis-adaptateurs/src/exports.rs",
        "garde_dossier_de_l_offre_prend_les_droits_de_la_racine",
    ),
];

fn racine() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn garde_ne_pas_supprimer_les_tests_de_garde() {
    let mut fautes = Vec::new();
    for (fichier, test) in GARDES {
        let Ok(source) = std::fs::read_to_string(racine().join(fichier)) else {
            fautes.push(format!("{fichier} : fichier absent"));
            continue;
        };
        let lignes: Vec<&str> = source.lines().collect();
        let Some(i) = lignes.iter().position(|l| l.contains(&format!("fn {test}("))) else {
            fautes.push(format!("{fichier} : test {test} supprimé ou renommé"));
            continue;
        };
        let attributs = lignes[..i].iter().rev().take_while(|l| {
            let l = l.trim();
            l.starts_with("#[") || l.starts_with("///")
        });
        let actif = attributs
            .clone()
            .any(|l| l.contains("test]") || l.contains("test("));
        if !actif || attributs.clone().any(|l| l.contains("ignore")) {
            fautes.push(format!(
                "{fichier} : test {test} désactivé (#[test] retiré ou #[ignore])"
            ));
        }
    }
    assert!(
        fautes.is_empty(),
        "une garde a disparu : elle protège une promesse faite à l'utilisateur (voir AGENTS.md).\n{}",
        fautes.join("\n")
    );
}

fn fichiers(dossier: &Path, sortie: &mut Vec<PathBuf>) {
    let Ok(entrees) = std::fs::read_dir(dossier) else {
        return;
    };
    for e in entrees.flatten() {
        let chemin = e.path();
        if chemin.is_dir() {
            fichiers(&chemin, sortie);
        } else {
            sortie.push(chemin);
        }
    }
}

#[test]
fn garde_aucun_code_d_envoi_de_courriel() {
    // Bibliothèques d'envoi de courriel connues, et motifs d'envoi (assemblés pour ne pas se dénoncer).
    let paquets = ["lettre", "async-smtp", "mail-send", "smtp"];
    let motifs = [
        ["sm", "tp"].concat(),
        [":5", "87"].concat(),
        [":4", "65"].concat(),
        ["send", "mail"].concat(),
    ];
    let mut liste = Vec::new();
    fichiers(&racine().join("crates"), &mut liste);
    let mut fautes = Vec::new();
    for chemin in liste.iter().filter(|c| !c.ends_with("gardes.rs")) {
        let Ok(source) = std::fs::read_to_string(chemin) else {
            continue;
        };
        let est_manifeste = chemin.ends_with("Cargo.toml");
        for ligne in source.lines().map(str::trim) {
            if est_manifeste {
                let nom = ligne.split(['=', ' ', '.']).next().unwrap_or_default();
                if paquets.contains(&nom) {
                    fautes.push(format!("{} : dépendance d'envoi « {nom} »", chemin.display()));
                }
            } else if !ligne.starts_with("//") {
                let bas = ligne.to_lowercase();
                if let Some(m) = motifs.iter().find(|m| bas.contains(m.as_str())) {
                    fautes.push(format!("{} : « {m} » dans « {ligne} »", chemin.display()));
                }
            }
        }
    }
    assert!(
        fautes.is_empty(),
        "Tamis n'envoie jamais rien : aucun code d'envoi n'est accepté.\n{}",
        fautes.join("\n")
    );
}
