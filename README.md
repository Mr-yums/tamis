# Tamis — trouver, trier, préparer ses candidatures

Tamis collecte des offres d'emploi, les trie **exigence par exigence** face à ton CV (avec une citation de
l'offre et une citation du CV pour chaque point), range tout dans un tableau, et prépare des **brouillons** :
en emploi, une lettre et un CV adaptés à l'entreprise et à l'offre ; en freelance, un message type adapté à la
mission (le besoin du client d'abord, jamais de prix). Ton IA les met dans tes Brouillons Gmail, ou tu les
copies toi-même.

**Tamis n'envoie jamais rien.** Il n'y a aucun code d'envoi dans le logiciel : tu relis, tu envoies toi-même.
Un brouillon déjà déposé n'est redéposé qu'après ta confirmation (sinon Gmail en aurait deux).

![Tableau](docs/captures/01-tableau.png)

## Démarrer (démo, 2 minutes)

Il faut [Docker](https://docs.docker.com/get-docker/). Récupère le projet (bouton vert **Code › Download ZIP**, ou `git clone`),
ouvre un terminal dans son dossier, puis :

```bash
docker compose up -d --build
```

Si la construction échoue sur « Temporary failure resolving » (DNS bloqué par un pare-feu pendant la
construction), construis une fois avec `docker build --network host -t tamis:local .` puis lance
`docker compose up -d --no-build`.

Ouvre <http://127.0.0.1:8890> (uniquement depuis ta machine : Tamis refuse toute requête dont l'adresse
n'est pas locale). La démo charge 20 vraies offres Glassdoor (Lyon, décembre 2026, collectées
une fois avec Bright Data et rejouées depuis `exemples/`) et un CV fictif. Aucun appel payant n'est fait.

Sans agent IA branché, Tamis fait déjà :
- le **pré-filtre** sans IA (mots de l'intitulé, mots exclus, lieux) ;
- une **extraction des exigences par règles** (mots-clés retrouvés ou non dans le CV), clairement
  étiquetée « sans IA ». Les règles ne disent jamais ✖ : seul un agent juge qu'une exigence manque.

Avec ton IA branchée (Claude, ChatGPT… par MCP, voir plus bas), chaque offre est appréciée **exigence par
exigence** : remplie, en partie, manquante ou à vérifier, avec une citation exacte de l'offre et de ton CV
(vérifiées par Tamis : une citation introuvable est refusée). Les options au choix (« AWS, GCP ou Azure »)
comptent comme une seule exigence. Chaque carte affiche alors un **% de match** calculé par Tamis
(cœur du métier 60 %, reste 40 % ; obligatoire compte double, souhaitée simple ; « à vérifier » compté à part), avec ses raisons.
Une exigence centrale manquante plafonne le % à 40 % (et le dit) : une offre écartée n'affiche jamais « à moitié
bon ». Pas de CV, pas de % ; jamais de % sans les exigences derrière. Sans IA, la carte dit seulement
« x/y dans le CV » (mots-clés retrouvés), jamais un %.

**Filtres** au-dessus du tableau : mode (Emploi / Freelance, lu dans le texte de l'offre), % minimum, source,
colonne, lieu, télétravail, contrat, date. Ils restent en place d'une visite à l'autre ; le compteur dit
combien d'offres restent affichées.

## Réglages : tout se fait dans l'interface

Onglet **Réglages** (en haut). Rien à modifier dans Docker.

![Réglages](docs/captures/10-reglages.png)

- **Bright Data** : colle ta clé d'API ([où la trouver](https://docs.brightdata.com/api-reference/authentication)),
  puis le nom de ta **zone Web Unlocker** (« Enregistrer la zone »), puis **Tester la connexion**. Le test lit
  la liste des zones actives de ton compte : aucune recherche, aucun crédit consommé. Sans réseau, seul le
  format est vérifié, et l'écran le dit.
  - **Offre gratuite** : chaque compte Bright Data a [5 000 crédits gratuits par mois](https://docs.brightdata.com/general/account/billing-and-pricing/free-tier)
    (renouvelés le 1er, partagés entre tous tes usages Bright Data). Tamis s'en sert pour la **recherche web** :
    1 crédit par recherche Google, 1 par page de liste d'offres lue (Indeed par exemple), 1 par annonce lue ;
    une requête que Bright Data ne livre pas (erreur, réponse vide) n'est pas comptée.
  - **Une seule clé, une seule zone, rien n'est créé pour toi** : Tamis ne crée ni zone ni clé chez Bright Data.
    Pas à pas :
    1. Sur <https://brightdata.com>, crée ton compte (e-mail professionnel vérifié + moyen de paiement).
    2. **Account settings › API keys** : crée une clé. Choisis une **date d'expiration lointaine** (une clé expirée
       est refusée : Tamis affiche alors « Clé expirée » et ce qu'il faut faire). Le relevé des crédits gratuits
       exige une clé de niveau **Admin ou Finance** ; sans ce droit, tout marche sauf ce relevé.
    3. Dans ton tableau de bord, ajoute une zone de type **Web Unlocker**, nom au choix (`tamis_unlocker`).
    4. Dans Tamis › Réglages : colle la clé, puis le nom de la zone, puis **Tester la connexion**.
    LinkedIn Jobs, Indeed et Glassdoor (jeux de données Bright Data) utilisent la **même clé**, sans zone.
  - **Clé refusée** : Tamis dit pourquoi, avec le motif renvoyé par Bright Data (jamais la clé) : **expirée**
    (en créer une nouvelle avec une date plus lointaine), **invalide** (la recopier), ou **sans les droits
    nécessaires** (vérifier sa permission dans Account settings › API keys).
  - **Dépassement** : Bright Data ne coupe pas automatiquement au-delà des crédits gratuits (le solde passe en
    négatif). Tamis s'arrête donc à son **propre plafond mensuel** (Réglages › Collecte, 1 000 crédits par
    défaut) et réserve chaque crédit **avant** la requête. Le solde réel reste dans ton tableau de bord Bright Data.
- **Gmail** : **rien à régler** par défaut. Ton IA (Claude avec son connecteur Gmail officiel) crée les
  brouillons ; sans IA, le bouton **Ouvrir dans Gmail** de chaque brouillon ouvre une fenêtre de rédaction
  pré-remplie (le CV se glisse à la main : bouton **Télécharger le CV (PDF)**). *Avancé* (replié) : dépôt direct
  par IMAP avec un **mot de passe d'application** (16 lettres : validation en deux étapes activée →
  <https://myaccount.google.com/apppasswords>) ; **Tester** fait un LOGIN puis un LOGOUT, sans rien lire ni déposer.
- **Profil / CV** : importe ton CV (texte ou markdown). Chaque import crée une nouvelle version ; les
  anciennes restent dans **Documents**.
- **Sources de collecte** : coche les sources proposées à chaque collecte — **Recherche web** (par défaut),
  **LinkedIn Jobs**, **Indeed**, **Glassdoor**. Chaque ligne dit si la source est prête ou ce qui manque.
  Les identifiants des jeux de données viennent du [catalogue officiel](https://docs.brightdata.com/scrapers.json)
  (LinkedIn `gd_lpfll7v5hcqtkxl6l`, Indeed `gd_l4dx9j9sscpvs7no2`, Glassdoor `gd_lpfbbndm1xnopbrcr0`) ; ne les
  change que si Bright Data les modifie. Aucun de tes comptes LinkedIn ou Indeed n'est utilisé : Bright Data
  collecte des offres publiques.
- **Collecte** : nombre d'offres maximum par collecte, **crédits gratuits que Tamis peut utiliser par mois**
  (1 000 par défaut, réglable, partagé par toutes les sources), et la case **« L'agent IA peut lancer une
  collecte sans me demander »** (décochée par défaut ; même cochée, l'agent reste sous le plafond).
- **Consommation Bright Data** : pour le mois en cours, ce que Tamis a compté par source, à côté de ce que dit
  ton compte : requêtes et coût de ta zone ([`/zone/cost`](https://docs.brightdata.com/api-reference/account-management-api/Get_the_total_cost_and_bandwidth_stats_for_a_Zone))
  et crédits gratuits restants sur 5 000 ([`/trials/free_tier`](https://docs.brightdata.com/api-reference/account-management-api/Get_free_tier_credits)).
  Bright Data ne donne pas de relevé par jeu de données : pour LinkedIn, Indeed et Glassdoor, seul le compteur
  de Tamis et le total du compte font foi. Un champ que Bright Data ne renvoie pas s'affiche « inconnu ». Le
  relevé est gardé 15 minutes ; « Relire » le refait.

**Où vont tes secrets.** Ils sont chiffrés (ChaCha20-Poly1305) dans le volume de données `tamis-donnees`.
La clé de chiffrement est créée au premier démarrage dans un **autre volume**, `tamis-cle` (fichier
`cle-secrets`, droits 600) : une copie ou une sauvegarde des données seules ne permet pas de lire tes clés.
Honnêtement : quelqu'un qui a accès à ta machine (ou aux deux volumes) peut tout lire ; le chiffrement
protège d'une fuite de la base ou d'une sauvegarde. Si tu perds `tamis-cle`, tes offres et documents
restent intacts, mais il faut ressaisir la clé Bright Data et le mot de passe Gmail dans Réglages (l'écran
affiche « À ressaisir »). Un secret enregistré n'est jamais renvoyé par l'API ni affiché (seulement
« •••• 4 derniers caractères »), et n'apparaît dans aucun journal.

Si rien n'est configuré, un bandeau discret sur le tableau t'invite dans Réglages ; la démo reste utilisable.
Le bandeau ne parle de « démo » que tant que tes offres sont celles de la démo.

En haut du tableau, la tuile **Crédits du mois** montre les crédits Bright Data utilisés par Tamis sur ton
plafond (« 18 / 1 000 »), l'offre gratuite et, si le relevé du compte est connu, les crédits restants ; des
dollars n'apparaissent que si une collecte payante a eu lieu.

- **Ton IA** (carte des Réglages) : la commande à copier pour brancher Claude Code sur ton Tamis, et la phrase à
  lui dire. Tamis ne contient aucune IA et ne stocke aucune clé d'IA.

## Ton profil : ce que tu cherches et la fiche tirée du CV

Bouton **Profil** (en haut).

![Profil](docs/captures/passe-a/profil-fiche-bureau-clair.png)

- **Ce que tu cherches** : Emploi ou Freelance. Change le mode par défaut des collectes.
- **Fiche tirée de ton CV** : nom, poste visé, lieu, e-mail, téléphone, résumé, compétences, expériences,
  formations, langues. À chaque import de CV, Tamis la remplit **par règles, sans IA** (titres de sections
  « Compétences », « Expériences »…) et l'écran le dit ; les champs non trouvés sont listés « À compléter ».
  Chaque champ porte son origine (**règles**, **agent IA** ou **toi**). Tu corriges directement à l'écran ;
  ton agent IA peut compléter la fiche, sans jamais écraser tes corrections. Le CV reste la seule source des
  preuves : un mot de la fiche absent du CV est signalé.

## Collecter : tu choisis quoi

Bouton **Collecter** → panneau **Nouvelle collecte**.

![Nouvelle collecte](docs/captures/11-collecte.png)

- **Recherche** : poste ou mots-clés, lieu, pays, nombre d'offres visé (curseur, plafond réglable).
- **Ce que tu cherches** : **Emploi** (CDI, CDD…) ou **Freelance** (missions en indépendant : la recherche web
  ajoute « freelance OR indépendant OR mission » et vise aussi Malt, Upwork, Freelancer ; les jeux de données
  reçoivent « freelance » dans les mots-clés). Par défaut, le mode choisi dans ton profil.
- **Sources** (plusieurs à la fois, lancées l'une après l'autre ; cochées par défaut selon Réglages) :
  - **Recherche web · gratuite** (par défaut dès que la clé et la zone sont enregistrées) : Tamis cherche des
    annonces sur le web (Indeed, LinkedIn, Welcome to the Jungle, HelloWork, France Travail, APEC, sites carrière),
    garde seulement les **annonces individuelles**, puis lit chacune. Les pages de liste ou d'annuaire sont
    comptées à part (« résultats sans annonce ignorés »), jamais comme offres ; une annonce **expirée ou pourvue**
    est signalée et non rangée ; une page qui ne se lit pas donne une offre sans texte, refusée et comptée.
    L'intitulé, l'entreprise et le lieu sont lus dans la **page de l'annonce** (son titre, ses champs « Lieu : … »),
    sinon dans le titre du résultat, sinon « non indiquée » (rien n'est deviné). Les menus du site et sa liste
    d'« offres similaires » sont retirés du texte. Une page lue sans l'annonce (connexion, menus) est rangée dans
    « Écartées » avec l'étiquette **Illisible** ; une annonce située ailleurs que le lieu recherché est gardée et
    signalée dans le bilan.
  - **LinkedIn Jobs, Indeed, Glassdoor** : jeux de données Bright Data (Web Scraper API), **1 crédit par offre
    livrée** sur les mêmes 5 000 crédits gratuits du mois. Tamis réserve le nombre d'offres demandé avant de
    lancer, rend ce qui n'a pas été livré, et rend tout si Bright Data refuse le lancement.
  - **Démo** : les 20 offres fournies, filtrées sur ta machine (gratuit, sans clé ; seule à la fois).
- **Ce que ça consomme, avant de lancer** : « jusqu'à N crédits … X restants ce mois sous ton plafond », détaillé
  par source. Une collecte qui peut dépasser ton plafond est refusée d'avance ; une collecte qui peut dépasser
  les crédits gratuits **restants** du compte (relevé réel, sinon compteur de Tamis) demande ta confirmation,
  car la suite serait facturée par Bright Data.
- **Filtres** : le **type de contrat** est filtré **après coup** sur le texte de chaque offre (étiqueté comme tel).
  La **fraîcheur** (24 h / 7 j / 30 j) est affichée mais désactivée : aucune source ne donne de date fiable.
  Pas de rayon.
- **Recherches enregistrées** : nomme une recherche (« Data Lyon ») et relance-la en un clic.
- **Historique** : chaque collecte avec ses critères, ses offres, ses nouvelles et son coût (dollars ou crédits).
- **Une collecte à la fois** : un double clic, un autre onglet ou un agent ne peuvent pas en lancer une seconde
  pendant qu'une première tourne.

Une offre dont le texte est vide est refusée et comptée ; si aucune n'est lisible, la collecte est en échec.

## Documents

Onglet **Documents** : ton CV de base (et ses versions), et pour chaque offre le CV adapté et la lettre.

![Documents](docs/captures/12-documents.png)

Le journal d'activité (sous le tableau) dit qui a fait quoi, en phrases complètes :

![Journal](docs/captures/13-journal.png)

L'interface s'adapte de 1600 px au téléphone : captures par largeur dans `docs/captures/bureau/`
(1280, 1024, 900) et `docs/captures/mobile/` (390, 768), en thème clair et sombre.

Filtres par type, état (brouillon / déposé dans Gmail / envoyé par toi) et entreprise, recherche libre.
L'aperçu « page » montre ce qui a été **adapté** par rapport au CV de base (lignes ajoutées, retouches mot à
mot, retraits sur demande) et les alertes de contrôle. Actions : éditer, télécharger en Markdown ou texte,
**Imprimer / PDF** (par la fenêtre d'impression du navigateur : pas de générateur PDF côté serveur),
déposer dans Gmail, supprimer. Supprimer retire le CV adapté et la lettre de l'offre ensemble, remet la carte
en « Gardées » si elle était en « Brouillon prêt », et prévient que **le brouillon déjà déposé reste dans
Gmail**.

## Rédiger : lettre et CV (emploi), message type (freelance)

Onglet **Brouillon** de chaque offre :
- **Avec ton IA** (recommandé) : elle écrit une lettre qui nomme l'entreprise, reprend ce que l'offre demande et
  ce que fait l'entreprise (d'après la page lue), et un CV réorganisé pour l'offre. **La porte de Tamis refuse**
  tout passage de l'offre qui n'y est pas mot pour mot, toute preuve absente de ton CV, et tout nombre, nom propre
  ou compétence qui n'est ni dans ton CV ni dans l'offre (« 12 ans chez Google » inventé = refusé). Le détail
  « Vérifié par Tamis » liste les citations retrouvées.
- **Sans IA** : « Lettre + CV » pose un **modèle de base** honnête (intitulé, entreprise, compétences que l'offre et
  ton CV citent tous deux) ; le reste est marqué « [À compléter] ». Étiqueté « modèle de base (sans IA) ».
- **Freelance** : choisis un **message type** (réponse à une mission, prise de contact réseau, relance ;
  bibliothèque modifiable via « Mes messages types »). Champs `{poste}`, `{entreprise}`, `{besoin}`, `{apport}`,
  `{nom}`. Tamis vérifie : 600 caractères au plus, première phrase sur le client, aucun prix ni tarif, ni lien ni
  numéro. Bouton **Copier** : Tamis ne poste rien nulle part.
- Chaque texte s'édite **en pleine page** ; pour toi, les contrôles sont des alertes (tu restes maître du texte).

**Mettre dans Gmail** (rien n'est jamais envoyé) : 1) dis à ton IA « Mets le brouillon de Tamis pour … dans mes
brouillons Gmail » (phrase à copier dans l'onglet) ; elle joint le CV en PDF si son outil le permet (Tamis écrit le
fichier dans `exports/` et lui en donne la référence : voir `docs/mcp.md`), sinon elle te dit de le glisser ; 2) **Ouvrir dans Gmail** puis « C'est fait » ; 3) *avancé* : dépôt IMAP.

## Brancher un agent IA (Claude Code)

Le jugement fin (exigences centrales, couvertes / manquantes / à vérifier) et la rédaction des brouillons sont faits par
**ton** agent IA, via le serveur MCP de Tamis. Aucune clé d'IA n'est stockée dans Tamis.

```bash
claude mcp add --transport http tamis http://127.0.0.1:8890/mcp
```

Puis, dans Claude Code : « Trie les offres à lire dans Tamis et prépare les brouillons des offres gardées. »
Par défaut, l'agent **ne lance pas** de collecte réelle : il te propose les critères et tu lances toi-même
(il peut toujours utiliser la démo). Si tu coches « L'agent IA peut lancer une collecte sans me demander »
(Réglages › Collecte), il peut collecter, toujours sous ton plafond mensuel de crédits, et jamais au-delà des
crédits gratuits restants. L'agent peut aussi **compléter la fiche de ton profil** à partir de ton CV
(« Complète ma fiche de profil Tamis depuis mon CV ») : il ne remplace jamais ce que tu as corrigé, et un mot
absent du CV est signalé « absent du CV ». Il ne redépose jamais un brouillon déjà déposé dans Gmail.
Pour Gmail, active le connecteur Gmail de Claude (claude.ai › Paramètres › Connecteurs) : Claude Desktop et
Claude Code voient alors à la fois Gmail et Tamis.
L'agent suit les règles de `docs/regles-agent.md`. Tamis vérifie chaque citation : une citation introuvable
fait passer l'exigence « à vérifier », et le verdict est calculé par Tamis, pas par l'agent.

Détails, mode stdio et battement régulier : [docs/mcp.md](docs/mcp.md).

## Variables d'environnement (développeurs seulement)

Le client n'en a pas besoin. Elles restent acceptées en **secours** ; l'écran Réglages indique d'où vient
chaque valeur, et une valeur saisie dans l'écran prend le dessus.

| Variable | Rôle | Défaut |
|---|---|---|
| `TAMIS_BRIGHTDATA_CLE` (ou `…_FICHIER`) | clé d'API Bright Data (secours) | — |
| `TAMIS_GMAIL_ADRESSE` | adresse Gmail (secours) | — |
| `TAMIS_GMAIL_MOT_DE_PASSE` (ou `…_FICHIER`) | mot de passe d'application (secours) | — |
| `TAMIS_TARIF_POUR_MILLE_USD` | tarif de l'estimation de coût | `1.5` |
| `TAMIS_REJEU_FICHIER` | fichier des offres de démo | `exemples/snapshot-glassdoor-lyon-20.json` |
| `TAMIS_BOITE=demo` | boîte de démonstration en mémoire (pas Gmail) | — |
| `TAMIS_IMAP_SERVEUR` / `_PORT` / `_CHIFFREMENT=non` | autre serveur IMAP (clair : local seulement) | `imap.gmail.com:993` TLS |
| `TAMIS_CV_INITIAL` | CV importé au premier démarrage | CV fictif d'exemple |
| `TAMIS_COLLECTE_AU_DEMARRAGE` | rejouer la démo si la base est vide | `oui` en Docker, `non` sinon |
| `TAMIS_PORT` | port local publié par Docker | `8890` |
| `TAMIS_CLE_SECRETS` | fichier de la clé de chiffrement | `<données>/cle-secrets` (`/cle/cle-secrets` en Docker) |

Les données (offres, CV, brouillons, secrets chiffrés) sont dans le volume `tamis-donnees` ; la clé de
chiffrement dans le volume `tamis-cle`. Une installation plus ancienne qui avait la clé dans les données la
déménage toute seule au démarrage.

## Sans Docker

```bash
cargo run --release -p tamis          # http://127.0.0.1:8890
cargo test --workspace                # tests unitaires et d'intégration
```

Architecture : [docs/architecture.md](docs/architecture.md).

## Personnaliser avec ton agent

Tamis est fait pour être retouché par **ton** agent IA (Claude Code, Codex, Gemini, Cursor…). Le fichier
[AGENTS.md](AGENTS.md) à la racine lui dit ce qu'il peut changer librement, ce qu'il ne doit pas casser, et
quels tests lancer après chaque modification. Ouvre ton agent dans le dossier de Tamis et dis-lui, par exemple :

- « Passe Tamis en vert et orange. » (tout le thème est dans `web/css/theme.css`, clair et sombre)
- « Ajoute un message type de relance à 15 jours. »
- « Renomme la colonne "Gardées" en "À creuser". »
- « Ajoute "Kotlin" et "Swift" aux compétences reconnues sans IA. »
- « Écarte d'office les offres dont l'intitulé contient "stage". »
- « Mets le tableau sur trois colonnes en écran large. »

Ce que ton agent ne doit pas affaiblir (il est prévenu, et des tests `garde_…` cassent s'il essaie) : la porte
des citations, la vérification de la rédaction (rien d'inventé), le plafond de crédits, « rien n'est envoyé »,
le chiffrement des secrets et l'accès local seulement. Après sa modification, il lance `cargo test --workspace`
et `node --test tests-web/` ; si un test de garde casse, il revient en arrière au lieu de supprimer le test.

## Proposer ton amélioration

Ton agent a fait quelque chose d'utile à d'autres ? Partage-le.

- **Une idée, un souci** : ouvre une *issue* qui dit ce que tu voulais faire, ce que tu as vu, et (si possible)
  une capture d'écran.
- **Une modification** : ouvre une *pull request* courte, un seul sujet. On attend :
  - ce que ça change pour l'utilisateur, en deux ou trois phrases, avec une capture avant / après si c'est visuel ;
  - `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` et `node --test tests-web/` verts ;
  - aucun test `garde_…` supprimé, désactivé ou assoupli ;
  - un thème proposé = un fichier `web/css/theme.css` (clair et sombre lisibles) ;
  - aucune clé, aucun mot de passe, aucune donnée personnelle (CV réel, adresse, offres privées) dans le dépôt.
- Dis si un agent IA t'a aidé et lequel : ça nous aide à améliorer AGENTS.md.

## Merci à…

Les personnes dont l'amélioration a été reprise dans Tamis sont citées ici.

<!-- Format : - **Nom ou pseudo** — ce qui a été apporté (#numéro de la pull request ou de l'issue) -->

*(Personne encore : la première amélioration reprise ouvrira la liste.)*

## Licence

[MIT](LICENSE) : utilise-le, modifie-le, partage-le.
