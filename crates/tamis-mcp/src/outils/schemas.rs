//! Schémas JSON des outils MCP (ce que l'agent voit).

use serde_json::{json, Value};

fn outil(nom: &str, description: &str, proprietes: &Value, requis: &[&str]) -> Value {
    json!({
        "name": nom,
        "description": description,
        "inputSchema": {"type": "object", "properties": proprietes, "required": requis, "additionalProperties": false},
    })
}

/// Liste des outils exposés.
#[must_use]
pub fn definitions() -> Vec<Value> {
    let id =
        json!({"type": "string", "description": "Identifiant de l'offre (ex. glassdoor-1010316693229)."});
    let exigence = json!({
        "type": "object",
        "properties": {
            "libelle": {"type": "string", "description": "Exigence en quelques mots."},
            "citation_offre": {"type": "string", "description": "Passage COPIÉ MOT POUR MOT de l'offre."},
            "citation_cv": {"type": "string", "description": "Passage COPIÉ MOT POUR MOT du CV (obligatoire si statut ok ou partiel)."},
            "statut": {"type": "string", "enum": ["ok", "partiel", "manque", "a_verifier"], "description": "ok = rempli (le CV le prouve) ; partiel = en partie (moins d'années, outil voisin) ; manque = exigé et absent du CV ; a_verifier = information absente ou douteuse."},
            "central": {"type": "boolean", "description": "Exigence centrale du poste (2 à 5 par offre)."},
            "obligatoire": {"type": "boolean", "description": "false si l'offre la dit souhaitée (« apprécié », « un plus », « idéalement »). Défaut : true."},
            "nature": {"type": "string", "enum": ["competence", "experience", "diplome", "langue", "modalite"], "description": "experience = années ou séniorité ; ni experience, ni diplome, ni modalite ne sont centrales."},
            "alternatives": {"type": "array", "items": {"type": "string"}, "maxItems": 8, "description": "Options que l'offre accepte AU CHOIX (« AWS, GCP ou Azure ») : une seule exigence, une seule option prouvée suffit. Chaque option doit figurer dans citation_offre."},
            "note": {"type": "string", "description": "Justification courte."}
        },
        "required": ["libelle", "citation_offre", "statut", "central"],
        "additionalProperties": false
    });
    let criteres = json!({
        "mots_cles": {"type": "string", "description": "Poste ou mots-clés (obligatoire sans recherche_id)."},
        "lieu": {"type": "string", "description": "Ville ou région."},
        "pays": {"type": "string", "description": "Code pays sur deux lettres (FR par défaut)."},
        "nombre": {"type": "integer", "minimum": 1, "description": "Nombre d'offres visé (plafond réglé par l'humain)."},
        "contrats": {"type": "array", "items": {"type": "string", "enum": ["cdi", "cdd", "freelance", "interim", "stage", "alternance"]}, "description": "Filtré APRÈS COUP sur le texte de l'offre."},
        "mode": {"type": "string", "enum": ["emploi", "freelance"], "description": "Emploi ou missions freelance (par défaut : le mode choisi par le candidat)."},
        "source": {"type": "string", "enum": ["demo", "web", "linkedin", "indeed", "brightdata"], "description": "Une seule source : demo = offres déjà collectées, filtrées localement (gratuit) ; web = recherche web ; linkedin, indeed, brightdata (= Glassdoor) = jeux de données Bright Data. Toutes les sources réelles consomment les crédits gratuits du candidat (plafond mensuel) : lis d'abord estimer_collecte."},
        "sources": {"type": "array", "items": {"type": "string", "enum": ["web", "linkedin", "indeed", "brightdata"]}, "description": "Plusieurs sources réelles, lancées l'une après l'autre (remplace source)."},
        "recherche_id": {"type": "string", "description": "Relance une recherche enregistrée (remplace les critères)."},
        "confirmer_cout": {"type": "boolean", "description": "Réservé aux appels payants confirmés par l'humain ; un agent ne peut pas accepter un dépassement des crédits gratuits."}
    });
    let mut outils = vec![
        outil(
            "lister_offres",
            "Liste les offres du tableau (résumé). Filtre optionnel par colonne.",
            &json!({
                "colonne": {"type": "string", "enum": ["a_lire", "gardees", "brouillon_pret", "envoyee", "ecartees"]},
                "limite": {"type": "integer", "minimum": 1, "maximum": 200}
            }),
            &[],
        ),
        outil(
            "lire_offre",
            "Lit une offre complète : texte intégral, pré-filtre, exigences extraites par règles, appréciation et brouillon existants.",
            &json!({"offre_id": id}),
            &["offre_id"],
        ),
        outil("lire_profil", "Lit le CV du candidat (texte intégral) et ses critères de recherche.", &json!({}), &[]),
        outil("compteur", "Chiffres du tableau : offres trouvées, nouvelles du jour, coût estimé, cartes par colonne.", &json!({}), &[]),
        outil("lire_regles", "Relit les règles de travail de l'agent dans Tamis.", &json!({}), &[]),
        outil(
            "enregistrer_appreciation",
            "Enregistre l'appréciation d'une offre, exigence par exigence, avec citations. La porte vérifie chaque citation (introuvable = refusée, l'exigence passe « à vérifier »), CALCULE le verdict et le % de match ; la carte est rangée en conséquence.",
            &json!({
                "offre_id": id,
                "besoin": {"type": "string", "description": "Le besoin de l'entreprise, en une phrase."},
                "apport": {"type": "string", "description": "Ce que le candidat apporte à ce besoin, en une phrase."},
                "exigences": {"type": "array", "items": exigence, "minItems": 1, "maxItems": 20},
                "doute": {"type": "string", "description": "Doute bloquant éventuel (force « à vérifier »)."}
            }),
            &["offre_id", "besoin", "apport", "exigences"],
        ),
        outil(
            "deplacer_carte",
            "Déplace une carte du tableau. « envoyee » est réservée au candidat : l'agent n'envoie jamais rien.",
            &json!({"offre_id": id, "colonne": {"type": "string", "enum": ["a_lire", "gardees", "brouillon_pret", "ecartees"]}}),
            &["offre_id", "colonne"],
        ),
        outil(
            "enregistrer_brouillon",
            "Enregistre le brouillon d'une offre. Emploi (genre « lettre ») : lettre adaptée à l'ENTREPRISE et à l'OFFRE (la nomme, répond à ce que l'offre demande) + CV adapté (réorganisé, jamais inventé). Freelance (genre « message ») : message type adapté, besoin du client d'abord, jamais de prix. LA PORTE REFUSE (tu réécris) : citation de l'offre introuvable, preuve du CV introuvable, nombre, nom propre ou compétence absents du CV et de l'offre. Rien n'est envoyé.",
            &json!({
                "offre_id": id,
                "genre": {"type": "string", "enum": ["lettre", "message"], "description": "lettre (Emploi, défaut) ou message (Freelance)."},
                "modele": {"type": "string", "description": "Identifiant du message type de départ (Freelance), voir lister_messages_types."},
                "objet": {"type": "string"},
                "destinataire": {"type": "string", "description": "Adresse du recruteur si l'offre en donne une."},
                "lettre": {"type": "string", "description": "Lettre (moins de 1 800 caractères) ou message (600 au plus)."},
                "cv_adapte": {"type": "string", "description": "CV adapté (obligatoire pour une lettre, facultatif pour un message)."},
                "citations_offre": {"type": "array", "items": {"type": "string"}, "minItems": 1, "maxItems": 12, "description": "Passages de l'offre (ce qu'elle demande, ce que fait l'entreprise, le besoin) auxquels le texte répond, COPIÉS MOT POUR MOT."},
                "appuis": {"type": "array", "maxItems": 12, "items": {"type": "object", "properties": {
                    "phrase": {"type": "string", "description": "Phrase du texte qui affirme quelque chose sur le candidat, recopiée."},
                    "citation_cv": {"type": "string", "description": "Passage du CV qui la prouve, COPIÉ MOT POUR MOT."}
                }, "required": ["phrase", "citation_cv"], "additionalProperties": false}, "description": "Chaque affirmation sur le candidat et sa preuve dans le CV."}
            }),
            &["offre_id", "objet", "lettre", "citations_offre"],
        ),
        outil(
            "deposer_brouillon_gmail",
            "Option avancée (IMAP + mot de passe d'application réglés par le candidat) : dépose le brouillon dans le dossier Brouillons. N'ENVOIE RIEN. Voie par défaut : preparer_brouillon_gmail + ton connecteur Gmail.",
            &json!({"offre_id": id}),
            &["offre_id"],
        ),
    ];
    outils.extend(autres(&criteres));
    outils
}

/// Collecte et documents.
fn autres(criteres: &Value) -> Vec<Value> {
    vec![
        outil(
            "estimer_collecte",
            "Estime le coût d'une collecte AVANT de la lancer (« ~X offres ≈ Y $, estimation »). Gratuit.",
            criteres,
            &[],
        ),
        outil(
            "collecter",
            "Lance une collecte avec ces critères. Démo : gratuite, toujours permise. Sources réelles (web, LinkedIn, Indeed, Glassdoor) : REFUSÉES par défaut à l'agent — l'humain les lance depuis l'interface, ou t'y autorise dans Réglages (toujours sous son plafond mensuel de crédits). Ne réessaie jamais en découpant.",
            criteres,
            &[],
        ),
        outil(
            "proposer_profil",
            "Complète la fiche de profil du candidat à partir de son CV (lis-le d'abord avec lire_profil). Copie les valeurs du CV, n'invente rien : Tamis marque « absente du CV » toute valeur dont les mots n'y figurent pas, et ne remplace jamais une valeur saisie par le candidat. Champs : nom, titre, lieu, email, telephone, resume ; listes : competences, experiences (une ligne : poste — entreprise, lieu (dates)), formations, langues.",
            &json!({
                "champs": {"type": "object", "properties": {
                    "nom": {"type": "string"}, "titre": {"type": "string"}, "lieu": {"type": "string"},
                    "email": {"type": "string"}, "telephone": {"type": "string"}, "resume": {"type": "string"}
                }, "additionalProperties": false},
                "listes": {"type": "object", "properties": {
                    "competences": {"type": "array", "items": {"type": "string"}, "maxItems": 40},
                    "experiences": {"type": "array", "items": {"type": "string"}, "maxItems": 40},
                    "formations": {"type": "array", "items": {"type": "string"}, "maxItems": 40},
                    "langues": {"type": "array", "items": {"type": "string"}, "maxItems": 40}
                }, "additionalProperties": false}
            }),
            &[],
        ),
        outil(
            "lister_messages_types",
            "Bibliothèque des messages types du candidat (Freelance) : réponse à une mission, prise de contact réseau, relance… Avec offre_id, chaque modèle est aussi rendu rempli (aperçu) pour cette offre.",
            &json!({"offre_id": {"type": "string", "description": "Offre visée (facultatif)."}}),
            &[],
        ),
        outil(
            "preparer_brouillon_gmail",
            "Tout ce qu'il faut pour créer le brouillon dans Gmail avec TON connecteur Gmail : destinataire, objet, corps (lettre ou message), nom du fichier CV, et les consignes. Tamis n'a pas accès à Gmail et n'envoie rien.",
            &json!({"offre_id": {"type": "string"}}),
            &["offre_id"],
        ),
        outil(
            "piece_jointe_cv",
            "Écrit le CV adapté du brouillon (PDF par défaut, ou Markdown) dans un fichier local et rend chemin absolu, sha256, taille, nom, type, et « piece_jointe » prête : content = sha256:<empreinte>:<chemin> (référence de fichier), filename, mimeType. Passe-la telle quelle à ton outil de brouillon Gmail : ne recopie jamais le contenu. mode « base64 » : ancien rendu en base64, déconseillé (une copie à la main l'altère).",
            &json!({"offre_id": {"type": "string"}, "format": {"type": "string", "enum": ["pdf", "md"]},
                    "mode": {"type": "string", "enum": ["fichier", "base64"], "description": "fichier (défaut) ou base64 (déconseillé)."}}),
            &["offre_id"],
        ),
        outil(
            "confirmer_brouillon_gmail",
            "À appeler APRÈS avoir créé le brouillon dans Gmail : Tamis note « dans Gmail » et range la carte en « Brouillon prêt ». cv_joint = true seulement si la réponse de ton outil Gmail montre la pièce jointe ; sinon false (CV à joindre).",
            &json!({"offre_id": {"type": "string"}, "cv_joint": {"type": "boolean"}}),
            &["offre_id", "cv_joint"],
        ),
        outil("lister_recherches", "Liste les recherches enregistrées par l'humain (nom, critères, dernier lancement).", &json!({}), &[]),
        outil(
            "lister_documents",
            "Liste la bibliothèque : CV de base (versions), CV adaptés et lettres, avec état (brouillon / déposé / envoyé) et alertes.",
            &json!({"type": {"type": "string", "enum": ["cv_base", "cv_adapte", "lettre"]}}),
            &[],
        ),
        outil(
            "lire_document",
            "Lit un document : texte, alertes et, pour un CV adapté, ce qui a changé par rapport au CV de base. La suppression reste humaine.",
            &json!({"document_id": {"type": "string", "description": "Ex. cv-glassdoor-1010316693229, lettre-…, cv-base-1."}}),
            &["document_id"],
        ),
    ]
}
