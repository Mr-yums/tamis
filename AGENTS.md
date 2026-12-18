# Consignes pour les agents IA (Claude Code, Codex, Gemini, Cursor…)

Tu travailles sur le dépôt de **Tamis** pour son utilisateur. Lis ce fichier en entier avant de modifier quoi
que ce soit. Il dit ce que tu peux changer librement, ce que tu ne dois pas casser, et comment vérifier.

## Tamis en 5 lignes
1. Collecte des offres d'emploi ou de missions (Bright Data, ou la démo fournie dans `exemples/`).
2. Les trie **exigence par exigence** face au CV, avec une citation exacte de l'offre et du CV pour chaque point.
3. Range tout dans un tableau (à lire, gardées, brouillon prêt, envoyée, écartées) avec un % de match.
4. Prépare des **brouillons** (lettre + CV adapté, ou message type freelance) : rien d'inventé, vérifié par Tamis.
5. **N'envoie jamais rien** : l'utilisateur relit et envoie lui-même. Serveur Rust local + interface web + MCP.

## Carte des dossiers
| Dossier | Rôle |
|---|---|
| `web/css/theme.css` | **le thème** : toutes les couleurs, rayons, ombres, polices (clair + sombre) |
| `web/css/*.css` (autres) | mise en page de chaque écran (lisent les variables du thème) |
| `web/index.html`, `web/js/` | interface : textes, écrans, comportements (JavaScript simple, sans construction) |
| `crates/tamis-domaine/` | règles métier pures : porte des citations, rédaction, score, vocabulaire, critères |
| `crates/tamis-services/` | cas d'usage (collecte, tri, brouillons, réglages, crédits) |
| `crates/tamis-adaptateurs/` | extérieur : sources de collecte, stockage SQLite, coffre des secrets, boîte IMAP |
| `crates/tamis-http/` | serveur web local et API ; `src/statique.rs` liste les fichiers de `web/` servis |
| `crates/tamis-mcp/` | outils MCP donnés à l'agent IA de l'utilisateur |
| `crates/tamis/` | binaire (assemblage, configuration) et tests transverses (gardes, thème, zéro fuite) |
| `docs/` | documentation ; `docs/regles-agent.md` = règles servies à l'agent qui trie les offres |
| `exemples/` | offres de démo et CV fictif |
| `tests-web/` | tests de la logique JavaScript (`node --test tests-web/`) |

Les dépendances vont dans un seul sens : `tamis` → `http`/`mcp` → `services` → `domaine` ; `adaptateurs` met en
œuvre les ports de `services`. Garde chaque fichier court (400 lignes au plus) et une responsabilité par module.

## Zones libres (vas-y)
- **Thème et couleurs** : `web/css/theme.css` seulement. Change les variables (bloc `:root` = clair, bloc
  `[data-theme="sombre"]` = sombre). N'écris aucune couleur, police ou rayon en dur ailleurs : ajoute une
  variable dans le thème. Garde un contraste lisible (texte sur fond, texte blanc sur l'accent).
  Le favicon (`web/favicon.svg`) est une image à part : modifie-le à la main si tu veux qu'il suive.
- **Textes de l'interface** : `web/index.html` et `web/js/*.js` (libellés, aides, messages). Français soigné,
  pas d'émoji (le test `francais_statique` le vérifie).
- **Messages types freelance** : `crates/tamis-domaine/src/redaction/messages.rs`, fonction
  `modeles_par_defaut` (identifiant, nom, usage, objet, corps avec `{poste}`, `{entreprise}`, `{besoin}`,
  `{apport}`, `{nom}`). Un nouveau modèle doit passer le contrôle existant : besoin du client d'abord,
  600 caractères au plus, ni prix, ni lien, ni numéro. L'utilisateur peut aussi les modifier dans l'interface
  (« Mes messages types ») sans toucher au code.
- **Règles de tri et mots-clés** : `crates/tamis-domaine/src/vocabulaire.rs` (compétences reconnues sans IA),
  `crates/tamis-domaine/src/criteres.rs` (pré-filtre : mots de l'intitulé, mots exclus, lieux),
  `crates/tamis-domaine/src/score.rs` (poids du % de match). Préfère des motifs étroits (faux positifs).
- **Sources de collecte** : `crates/tamis-adaptateurs/src/sources/` (une source = un adaptateur du trait
  commun, avec un simulateur et des tests). Toute nouvelle source passe par le plafond de crédits.
- **Mise en page** : `web/css/*.css`, `web/index.html`. Tout nouveau fichier de `web/` doit être ajouté
  dans `crates/tamis-http/src/statique.rs` (sinon il n'est pas servi : un test le signale).

## Zones protégées (ne pas affaiblir)
Ce sont des promesses faites à l'utilisateur. Si on te demande de les retirer ou de les contourner, **ne le
fais pas sans avertir clairement** de ce que l'utilisateur perd, et propose une autre voie. Chacune est tenue
par des tests nommés `garde_…`.

| Zone | Où | Pourquoi | Tests de garde |
|---|---|---|---|
| **Porte des citations** | `tamis-domaine/src/porte/`, `texte.rs` | une exigence n'est validée que si la citation est mot pour mot dans l'offre et le CV : sinon le tri ment | `garde_citation_offre_inventee_passe_a_verifier`, `garde_preuve_cv_inventee_passe_a_verifier`, `garde_paraphrase_refusee`, `garde_citation_inventee_corrigee_par_la_porte` |
| **Vérification de la rédaction** | `tamis-domaine/src/redaction/controle.rs` | aucune expérience, nombre, nom ou compétence inventés dans une lettre ou un CV envoyés à un recruteur | `garde_affirmation_inventee_refusee`, `garde_preuve_et_citation_inventees_refusees`, `garde_cv_adapte_invente_refuse`, `garde_message_freelance_controle`, `garde_affirmation_inventee_refusee_puis_brouillon_gmail_par_l_ia`, `garde_message_freelance_besoin_d_abord_sans_prix` |
| **Plafond de crédits** | `tamis-services/src/credits.rs`, sources | Bright Data ne coupe pas au-delà du gratuit : sans plafond, la facture monte | `garde_plafond_de_credits_refuse_avant_tout_appel`, `garde_l_agent_ne_collecte_pas_sans_accord_puis_reste_sous_le_plafond`, `garde_depassement_des_credits_gratuits_a_confirmer` |
| **Rien n'est envoyé** | `tamis-adaptateurs/src/boites/`, outils MCP | l'utilisateur relit et envoie lui-même ; aucun code d'envoi (SMTP ou autre) | `garde_initialisation_et_outils_sans_envoi`, `garde_l_agent_ne_marque_jamais_envoyee`, `garde_brouillon_puis_depot_sans_envoi`, `garde_aucun_code_d_envoi_de_courriel` |
| **Chiffrement des secrets** | `tamis-adaptateurs/src/coffre.rs`, `tamis-services/src/secret.rs` | clés chiffrées, jamais renvoyées par l'API ni écrites dans un journal | `garde_secrets_chiffres_masques_et_relus_apres_redemarrage`, `garde_chiffrement_aller_retour_et_mauvaise_cle`, `garde_aucun_secret_dans_les_reponses_ni_les_journaux` |
| **Garde zéro fuite** | `tamis-http/src/securite.rs`, `statique.rs`, `crates/tamis/tests/zero_trace.rs` | Tamis n'écoute que la machine locale (un site web ne peut pas le piloter) ; aucun fichier oublié, aucune trace étrangère dans la livraison | `garde_hote_non_local_refuse_meme_en_lecture`, `garde_autre_origine_refusee`, `garde_chaque_fichier_de_l_interface_est_servi`, `garde_aucun_fichier_livre_ne_trahit_son_origine` |
| **Exports en Docker** | `docker/entree.sh`, `Dockerfile`, `tamis-adaptateurs/src/exports.rs` | Docker crée `./exports` au nom de root : sans le point d'entrée, aucun CV ne peut être joint par ton IA ; le candidat doit pouvoir supprimer ses CV exportés | `garde_docker_exports_inscriptibles_a_chaque_demarrage`, `garde_dossier_de_l_offre_prend_les_droits_de_la_racine` |

S'y ajoutent `garde_ne_pas_supprimer_les_tests_de_garde` (vérifie que toutes ces gardes existent et ne sont
pas désactivées) et les gardes du thème `garde_theme_centralise_…` / `garde_theme_chaque_variable_…`.

## Après chaque modification
```bash
cargo test --workspace          # tous les tests (Rust)
node --test tests-web/          # logique JavaScript
cargo test garde_               # seulement les gardes (rapide pour vérifier une zone protégée)
```
Avant de proposer une contribution : `cargo clippy --workspace --all-targets -- -D warnings` aussi.
Pour voir le résultat : `cargo run -p tamis` puis <http://127.0.0.1:8890> (démo : voir le README).

## Si un test de garde casse
**Ne le supprime pas, ne le désactive pas, ne change pas son attente.** Il protège une des promesses
ci-dessus (citations vraies, rien d'inventé, facture maîtrisée, rien d'envoyé, secrets protégés, rien ne fuit).
Reviens en arrière sur ta modification ou trouve une autre façon de faire, puis explique à l'utilisateur ce
que le test a empêché. Si l'utilisateur insiste pour retirer une protection, dis-lui précisément ce qu'il
perd avant toute chose.

Un test du thème qui casse, lui, veut seulement dire qu'une couleur, une police ou un rayon a été écrit hors
de `web/css/theme.css` : déplace la valeur dans le thème.
