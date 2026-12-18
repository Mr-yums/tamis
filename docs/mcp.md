# Serveur MCP de Tamis

Tamis expose un serveur MCP (Model Context Protocol) : un agent IA y lit les offres et le CV, enregistre ses
appréciations, range les cartes et prépare les brouillons. Les règles que l'agent doit suivre sont dans
[regles-agent.md](regles-agent.md) ; elles sont envoyées à l'agent à la connexion (champ `instructions`) et
relisibles avec l'outil `lire_regles`.

## Outils

| Outil | Effet |
|---|---|
| `lister_offres` | résumé des cartes avec le % de match (filtre `colonne`, `limite`) |
| `lire_offre` | texte intégral, pré-filtre, exigences par règles, appréciation, brouillon |
| `lire_profil` | CV intégral, critères, mode (emploi / freelance), fiche du profil et champs à compléter |
| `proposer_profil` | complète la fiche du profil depuis le CV ; ne remplace jamais une valeur saisie par le candidat ; une valeur dont les mots ne sont pas dans le CV est marquée « absente du CV » |
| `compteur` | offres trouvées, nouvelles du jour, coût estimé, cartes par colonne |
| `lire_regles` | règles de travail de l'agent |
| `enregistrer_appreciation` | exigences + citations → **porte** → verdict et % de match calculés, carte rangée, citations refusées listées |
| `deplacer_carte` | `a_lire`, `gardees`, `brouillon_pret`, `ecartees` (jamais `envoyee`) |
| `enregistrer_brouillon` | Emploi : lettre + CV adapté ; Freelance : message type adapté. Passe par la **porte de la rédaction** (refus si une citation ou une preuve est introuvable, ou si un fait n'est ni dans le CV ni dans l'offre) |
| `lister_messages_types` | bibliothèque des messages types du candidat (Freelance), remplis pour une offre si `offre_id` est donné |
| `preparer_brouillon_gmail` | destinataire, objet, corps et nom du CV pour que **l'IA crée le brouillon avec son connecteur Gmail** ; consignes jointes |
| `piece_jointe_cv` | écrit le CV adapté en PDF (ou Markdown) dans le dossier des exports et rend chemin absolu, SHA-256, taille, nom, type et `piece_jointe` prête (`content` = `sha256:<hex>:<chemin>`) ; `mode: "base64"` = ancien rendu, déconseillé |
| `confirmer_brouillon_gmail` | l'IA confirme le brouillon créé dans Gmail (`cv_joint` vrai seulement si la réponse de son outil montre la pièce jointe) : carte « Brouillon prêt » |
| `deposer_brouillon_gmail` | option avancée : dépôt IMAP (mot de passe d'application) dans le dossier Brouillons, **sans envoi** ; refusé si le brouillon y est déjà |
| `estimer_collecte` | offres visées et crédits estimés d'une collecte, par source (aucun appel) |
| `collecter` | collecte avec critères (`mots_cles`, `lieu`, `pays`, `nombre`, `contrats`, `mode`) ou `recherche_id` ; `source` : `demo` (défaut), `web`, `linkedin`, `indeed`, `brightdata` (Glassdoor) ; `sources` : plusieurs sources réelles à la suite |
| `lister_recherches` | recherches enregistrées par le candidat |
| `lister_documents` | CV de base (versions), CV adaptés, lettres, avec état et alertes |
| `lire_document` | texte, différences avec le CV de base, alertes |

Il n'existe aucun outil d'envoi ni de suppression. Marquer une candidature « envoyée », supprimer un
document, saisir une clé ou un mot de passe : réservé au candidat, dans l'interface.

## Collecte par un agent : accord du candidat et plafond

- Par défaut (`source: "demo"`), `collecter` filtre les offres de démonstration déjà collectées (gratuit,
  toujours permis).
- Une source réelle (`web`, `linkedin`, `indeed`, `brightdata`) consomme les **crédits gratuits** Bright Data du
  candidat (1 par recherche, par page de liste et par annonce lue pour le web, 1 par offre livrée pour les jeux de données).
- **Par défaut, l'agent ne lance aucune collecte réelle** : Tamis refuse (« l'agent ne lance pas de collecte
  réelle sans ton accord… ») et l'agent propose les critères au candidat. Le candidat peut l'autoriser
  (Réglages › Collecte › « L'agent IA peut lancer une collecte sans me demander »).
- Même autorisé : lire d'abord `estimer_collecte` ; Tamis refuse d'avance une collecte qui peut dépasser le
  plafond mensuel du candidat, et une collecte qui peut dépasser les crédits gratuits **restants** du compte
  (la suite serait facturée) : seul le candidat peut confirmer celle-là.
- Le mode (`emploi` / `freelance`) vaut par défaut celui du profil du candidat.

## La porte (ce que Tamis vérifie)

Pour chaque exigence proposée par l'agent :
1. la `citation_offre` doit se retrouver mot pour mot dans l'offre (après normalisation des espaces,
   apostrophes et tirets ; fragments séparés par « … », retour à la ligne ou « ; »). Sinon elle est
   **refusée** : elle n'est jamais affichée comme citation (seulement dans la note, marquée introuvable),
   l'exigence passe **à vérifier** et l'outil la liste dans `citations_refusees` ;
2. un statut `ok` (rempli) ou `partiel` exige une `citation_cv` retrouvée mot pour mot dans le CV ; sinon
   l'exigence passe **à vérifier** et la preuve est effacée ;
3. une exigence dont la citation la dit souhaitée (« apprécié », « un plus », « idéalement »…) est comptée
   souhaitée et n'est jamais centrale ; les années d'expérience, diplômes et modalités ne sont jamais centraux ;
4. alternatives : chaque option déclarée (`alternatives`) doit figurer dans la citation de l'offre ; une
   exigence `manque` qui n'est qu'une autre option d'une exigence prouvée (même passage, options reliées par
   « ou » ou « / ») est rattachée à celle-ci au lieu d'être comptée comme manque.

Le verdict est recalculé : une exigence centrale `manque` (citation vérifiée) → **écartée** ; toutes les
centrales `ok` → **gardée** ; sinon (une centrale partielle ou à vérifier, ou un doute de l'agent) → **à vérifier**.
Une offre écartée par le pré-filtre (critères du candidat) reste écartée, quel que soit le verdict.

## La porte de la rédaction

Une lettre, un message ou un CV adapté écrit par l'agent passe la porte ou est **refusé** (l'agent réécrit) :
1. chaque passage de `citations_offre` doit se retrouver mot pour mot dans l'offre, et il en faut au moins
   un (ce que l'offre demande, ce que fait l'entreprise, le besoin du client) ;
2. chaque `appui` doit avoir sa phrase dans le texte et sa `citation_cv` mot pour mot dans le CV ;
3. une lettre doit nommer l'entreprise (si l'offre la donne) ;
4. aucun **nombre**, **nom propre** (mot à majuscule hors début de phrase, sigle) ni **compétence connue** du
   texte ne peut manquer à la fois au CV et à l'offre ; pour le CV adapté, la source est le CV d'origine
   (plus l'entreprise et l'intitulé). Les dates et les durées d'échange (« 20 minutes ») ne comptent pas ;
5. un message Freelance : 600 caractères au plus, première phrase sur le client (jamais « je… »), aucun
   prix, tarif, TJM ni forfait, ni lien ni numéro, aucun « [À compléter] » restant.
Pour le candidat (interface), les mêmes contrôles sont des **alertes** : il reste maître de son texte.
Limite connue : une compétence citée par l'offre passe la règle 4 même si la lettre l'attribue au candidat ;
elle est alors signalée en alerte (« n'apparaît pas dans le CV d'origine ») et les `appuis` restent la preuve.

## Gmail : trois voies, aucun envoi

- **Par l'IA du candidat (défaut)** : Claude (Desktop ou Code) avec le connecteur Gmail officiel et Tamis
  branché. L'IA appelle `preparer_brouillon_gmail`, puis `piece_jointe_cv`, crée le brouillon avec son outil
  Gmail en passant la pièce jointe **par référence de fichier**, puis `confirmer_brouillon_gmail`. Si son outil
  ne prend pas de pièce jointe, le candidat glisse le CV (bouton « Télécharger le CV (PDF) » de l'onglet Brouillon).
- **Sans IA** : bouton « Ouvrir dans Gmail » (fenêtre de rédaction pré-remplie : destinataire, objet, corps ;
  adresse non documentée par Google, pas de pièce jointe possible par ce chemin) puis « C'est fait ».
- **Avancé** : IMAP + mot de passe d'application (Réglages › Gmail › Avancé), outil `deposer_brouillon_gmail`.

## Pièce jointe par référence de fichier

L'outil de brouillon du connecteur Gmail de Claude accepte, comme contenu d'une pièce jointe, une
**référence de fichier** `sha256:<64 hex minuscules>:<chemin absolu>` : l'application de l'IA lit elle-même le
fichier au moment de l'appel. Rien n'est recopié par l'IA (recopier un base64 « à la main » altère le fichier).

- Tamis écrit le CV dans `TAMIS_EXPORTS` (défaut : `<données>/exports`), un sous-dossier par offre
  (`<offre>/CV-<Nom>.pdf`), remplacé à chaque appel ; les exports de plus de 24 heures sont supprimés au
  suivant. Le fichier contient le CV : il reste sur ta machine.
- **Le fichier doit être lisible par l'application de ton IA**, sur la même machine. Sans Docker, c'est le cas.
- **En Docker** : ton IA tourne sur l'hôte et ne voit pas l'intérieur du conteneur. `docker-compose.yml` monte
  donc le dossier `./exports` de l'hôte sur `/exports` et donne à Tamis son chemin hôte (`TAMIS_EXPORTS_HOTE`,
  défaut `$PWD/exports`) : c'est ce chemin qui est rendu à l'IA. Le dossier est créé au premier lancement et
  rendu inscriptible par le conteneur (`docker/entree.sh`) : rien à faire ; tu peux supprimer les CV exportés
  depuis ta session (Tamis les efface de lui-même après 24 h). Si le chemin rendu
  n'existe pas sur l'hôte, l'outil de brouillon ne trouvera pas le fichier : la pièce jointe manquera, et
  l'IA doit le dire (« CV à joindre »).
- **Un destinataire est obligatoire** pour joindre par référence : l'outil de brouillon refuse une pièce
  jointe par référence quand `to`, `cc` et `bcc` sont vides (« doesn't show who gets its files », constaté le
  15/12/2026). Sans adresse dans l'offre, l'IA la demande au candidat ; sinon brouillon sans pièce jointe.
- Une IA dont l'outil ne connaît pas les références de fichier ne peut pas joindre le CV par ce chemin ;
  le mode `base64` existe encore pour de petits fichiers, mais il est déconseillé.

## Le % de match

Calculé par Tamis depuis les exigences, jamais donné par l'agent :
- le cœur du métier (exigences centrales) compte pour 60 %, le reste pour 40 % (une seule part si l'autre
  est vide) ; dans chaque part, poids : obligatoire 2, souhaitée 1 ; points : rempli 1, partiel ½, manque 0 ;
- les exigences **à vérifier** n'entrent pas dans le % : elles sont comptées à part, avec la fourchette
  (toutes manquantes → toutes remplies) ;
- une exigence **centrale manquante** (l'offre est alors écartée) **plafonne le % à 40 %**, fourchette
  comprise, et le dit (`plafond`, `coeur_manquant`) : une offre écartée n'affiche jamais « à moitié bon » ;
- pas de % sans CV, ni si toutes les exigences sont à vérifier ; les exigences repérées par règles (sans IA)
  n'en donnent pas non plus.
`lister_offres`, `lire_offre` et `enregistrer_appreciation` rendent `match` : `pourcentage`, `fourchette`,
`a_verifier`, les `raisons` (manques obligatoires d'abord), `plafond` (40 si une centrale manque, sinon
`null`) et `coeur_manquant`.

## Brancher Claude Code

### En HTTP local (le plus simple)

```bash
claude mcp add --transport http tamis http://127.0.0.1:8890/mcp
```

### En stdio, dans le conteneur

```bash
claude mcp add tamis -- docker compose -f /chemin/vers/tamis/docker-compose.yml exec -T tamis tamis mcp
```

Sans Docker : `claude mcp add tamis -- /chemin/vers/tamis mcp` (même `TAMIS_DONNEES` : l'agent utilise les
réglages enregistrés dans l'interface, sans jamais les voir).

## Battement régulier (exemple, à adapter)

Une collecte par jour puis un passage de l'agent. Exemple avec un minuteur systemd utilisateur :

```ini
# ~/.config/systemd/user/tamis-tri.service
[Service]
Type=oneshot
WorkingDirectory=/chemin/vers/tamis
ExecStart=/usr/bin/docker compose exec -T tamis tamis collecter
ExecStart=/usr/bin/claude -p "Relis les règles de Tamis (lire_regles), apprécie chaque offre « à lire », prépare les brouillons des offres gardées, puis fais-moi un bilan court." --allowedTools "mcp__tamis"

# ~/.config/systemd/user/tamis-tri.timer
[Timer]
OnCalendar=*-*-* 08:30
Persistent=true
[Install]
WantedBy=timers.target
```

`systemctl --user enable --now tamis-tri.timer`. L'agent ne dépose dans Gmail que si tu le lui demandes
(ajoute « et dépose les brouillons dans Gmail » à la consigne) ; rien n'est jamais envoyé.

## Sécurité

- Le serveur écoute sur `127.0.0.1` (le conteneur publie son port sur `127.0.0.1` seulement), et refuse
  toute requête dont l'en-tête `Host` n'est pas local (protection contre le « DNS rebinding »).
- `/mcp` n'a pas d'authentification : tout programme local peut l'appeler. Ne publie pas le port sur le réseau.
- Les actions de l'interface exigent l'en-tête `X-Tamis` et la même origine (protection CSRF) ; les réglages
  exigent en plus POST, l'en-tête `X-Tamis-Reglages` et une origine locale. Aucun outil MCP ne lit ni
  n'écrit un secret.
