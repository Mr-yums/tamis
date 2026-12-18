//! Docker : le dossier des exports doit être inscriptible à chaque démarrage, sans étape manuelle.
//! Sans cela, Docker crée `./exports` au nom de root et chaque CV en pièce jointe échoue
//! (« permission denied »). Voir `docker/entree.sh`.

use std::path::PathBuf;

fn lire(relatif: &str) -> String {
    let chemin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(relatif);
    std::fs::read_to_string(chemin).expect("fichier livré lisible")
}

/// GARDE — ne pas supprimer : protège les exports en Docker (CV joint par ton IA). Voir AGENTS.md.
#[test]
fn garde_docker_exports_inscriptibles_a_chaque_demarrage() {
    let dockerfile = lire("Dockerfile");
    assert!(
        dockerfile.contains("COPY docker/entree.sh /usr/local/bin/tamis-entree"),
        "le Dockerfile doit copier le point d'entrée docker/entree.sh"
    );
    assert!(
        dockerfile.contains("ENTRYPOINT [\"tamis-entree\"]"),
        "le Dockerfile doit démarrer par tamis-entree"
    );
    let entree = lire("docker/entree.sh");
    assert!(entree.contains("chmod 0777 /exports"), "le point d'entrée doit rendre /exports inscriptible");
    assert!(
        entree.contains("exec setpriv --reuid=tamis --regid=tamis --init-groups \"$@\""),
        "Tamis doit tourner sous le compte « tamis », jamais en root"
    );
    let compose = lire("docker-compose.yml");
    assert!(compose.contains(":/exports"), "le compose doit monter le dossier des exports de l'hôte");
    assert!(compose.contains("TAMIS_EXPORTS_HOTE"), "le compose doit donner le chemin hôte des exports");
}
