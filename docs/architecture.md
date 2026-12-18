# Architecture de Tamis

Un binaire Rust sert l'interface web, l'API JSON et le serveur MCP. Les données sont dans SQLite.
Le navigateur reçoit du HTML, du CSS et du JavaScript simples, embarqués dans le binaire (aucune
construction Node).

## Couches (les dépendances vont dans un seul sens)

```
tamis (binaire : configuration, assemblage, commandes)
  ├── tamis-http   (interface : API JSON, fichiers web, POST /mcp, garde CSRF)
  ├── tamis-mcp    (interface : protocole MCP, outils, transport stdio)
  ├── tamis-adaptateurs (SQLite, coffre chiffré, Bright Data, rejeu de fichier, IMAP, boîtes de démo)
  └── tamis-services    (cas d'usage + ports = traits)
        └── tamis-domaine (offres, profil, exigences, pré-filtre, extraction, porte, recherche, diff,
                           documents ; aucune E/S)
```

| Crate | Rôle |
|---|---|
| `tamis-domaine` | Notions métier et règles pures : `annonce` (annonce individuelle / liste / autre, annonce close, titre → intitulé + entreprise, requête de recherche), `lien` (liens web seulement, page publique), `Offre`, `Profil`, `Exigence`, `Criteres` (pré-filtre), `extraction` (règles sans IA), `porte/` (vérification des citations, verdict, statut partiel, exigences souhaitées et nature jamais centrales, alternatives « A ou B »), `score` (% de match depuis les exigences), `attributs` (contrats, mode, télétravail lus dans le texte, pour les filtres), `Brouillon` (contrôle anti-invention), `Recherche` (critères d'une collecte, filtre local), `diff` (CV adapté ↔ CV de base, ligne puis mot), `Document` (types, états, identifiants). |
| `tamis-services` | Cas d'usage : `Collecte` (estimation, confirmation, plafond de l'agent), `Recherches` (enregistrées), `Reglages`, `Documents`, `Tri`, `Appreciations`, `Tableau`, `Brouillons`, `Compteurs`, `Profils` (versions du CV), réunis dans la façade `Application`. Ports : `SourceOffres`, `Boite`, `Coffre` (secrets), `Connecteurs` (fabrique des sources et boîtes + tests de connexion), `Depot` (super-trait de `DepotOffres`, `DepotProfil`, `DepotBrouillons`, `DepotCollectes`, `DepotReglages`, `Journal`). |
| `tamis-adaptateurs` | `SqliteDepot` (rusqlite, `spawn_blocking`), `CoffreChiffre` (ChaCha20-Poly1305, clé dans un fichier 600), `ConnecteursReels`, `RechercheWeb` (offre gratuite : `POST /request`, recherche puis lecture Markdown), `serp` (lecture des résultats), `compte` (test de clé : zones actives), `BrightDataGlassdoor` (API datasets v3), `RejeuFichier`, `BoiteImap` (LOGIN / LIST / APPEND sur TLS, test LOGIN/LOGOUT), `BoiteMemoire` (démo), `FauxImap` (tests). |
| `tamis-http` | Routes axum, erreurs lisibles, fichiers `web/` embarqués, garde « même origine + en-tête `X-Tamis` », garde renforcée des réglages. |
| `tamis-mcp` | JSON-RPC MCP indépendant du transport ; 15 outils (aucun d'envoi ni de suppression) ; règles de l'agent. |
| `tamis` | `tamis` (serveur web), `tamis mcp` (stdio), `tamis collecter`, `tamis sante`, `tamis faux-imap PORT`. |

## Familles polymorphes (traits)

- **Source d'offres** (`SourceOffres`) : `RechercheWeb` (crédits gratuits, par défaut), `BrightDataGlassdoor`
  (payant), `RejeuFichier` (démo). `credits_max(nombre)` dit ce qu'une source consomme en crédits.
- **Budget de crédits** (`BudgetCredits`) : `CreditsMensuels` (services) réserve chaque crédit AVANT la
  requête, compteur persistant `credits.AAAA-MM`, plafond mensuel réglable (1 000 par défaut).
- **Boîte mail** (`Boite`) : `BoiteImap` (Gmail), `BoiteMemoire` (démo). Le trait n'a qu'une méthode
  d'écriture, `deposer_brouillon` : l'envoi n'existe pas. Sans Gmail configuré, le dépôt répond « Gmail
  n'est pas configuré : ouvre Réglages › Gmail ».
- **Connecteurs** : les sources et boîtes sont fabriquées **à chaque demande** à partir des réglages
  (secret déchiffré à la volée), avec repli sur les variables d'environnement (`Secours`). Changer une clé
  dans l'écran prend effet sans redémarrer.
- **Stockage** (`Depot`) : un trait par agrégat, réunis par héritage d'interface.

## Parcours d'une offre

1. **Collecte** : la source livre des enregistrements ; le texte de l'offre vient de `job_overview`. Une
   offre sans texte est refusée et comptée ; zéro offre lisible = collecte en échec.
2. **Pré-filtre** (sans IA) : intitulé visé, mots exclus, lieux → « À lire » ou « Écartées ».
3. **Extraction par règles** (sans IA) : vocabulaire de ~60 termes ; pour chaque terme de l'offre, la
   phrase exacte de l'offre et, si le CV le mentionne, la ligne exacte du CV. Jamais de ✖.
4. **Appréciation** (l'IA du candidat via MCP) : exigences, citations, statuts (rempli, partiel, manque, à
   vérifier), obligatoire ou souhaitée, nature, alternatives → la **porte** vérifie et calcule le verdict et le
   **% de match** (cœur du métier 60 %, reste 40 % ; obligatoire ×2, souhaitée ×1 ; « à vérifier » à part) → carte rangée (sauf si le candidat l'a
   déplacée à la main).
5. **Brouillon** (agent ou candidat) : lettre + CV adapté ; alerte si une compétence n'est pas dans le CV.
6. **Dépôt** IMAP dans Brouillons ; « Envoyée » est cochée par le candidat seulement.

Tout changement de CV ou de critères rejoue 2 et 3, et revérifie les preuves des appréciations existantes.

## Formulation (journal en français)

Module `tamis-services/src/formulation` : chaque ligne du journal est une `Phrase` = un **sujet** (« Tu »,
« L'agent Claude », « Tamis ») + le **reste**, verbe conjugué pour ce sujet (« as » / « a ») et possessifs
accordés (« ton compte » / « le compte »). `compter(n, nom)` accorde les quantités (« aucune alerte »,
« 1 alerte », « 2 alertes »). L'interface affiche le sujet et le reste séparés par une vraie espace ; elle
n'assemble aucune phrase. Une collecte identique déjà lancée le même jour est signalée (« de nouveau »,
« même recherche qu'à 18:05 »).

## Réglages et secrets

- Table `secrets(nom, nonce, chiffre)` : chaque valeur est chiffrée en ChaCha20-Poly1305 (nonce aléatoire de
  12 octets, nom du secret en donnée associée). La clé de 32 octets est créée au premier démarrage dans
  `TAMIS_CLE_SECRETS` (défaut `<données>/cle-secrets` ; création exclusive, droits 600, lien symbolique refusé).
- En Docker, la clé vit dans un **volume séparé** (`tamis-cle`, `TAMIS_CLE_SECRETS=/cle/cle-secrets`) :
  une copie du volume de données seul ne suffit pas. Une clé trouvée à l'ancien emplacement (dans les
  données) est déménagée au démarrage (copie 600, relecture, effacement). Elle ne quitte jamais la machine.
- L'API ne renvoie jamais un secret : seulement `enregistree`, `provenance` (réglages / environnement /
  absente) et un masque « •••• abcd ». Les journaux et les messages d'erreur ne contiennent aucun secret
  (test qui capture les journaux en niveau TRACE).
- Routes `/api/reglages*` : POST uniquement, en-tête `X-Tamis-Reglages: 1`, en-tête `Origin` local
  (127.0.0.1, localhost, [::1]) égal à `Host`. Sinon 405 ou 403.
- Test Bright Data : `GET /zone/get_active_zones` (lecture, ne lance aucune collecte). Les refus sont classés au
  même endroit (`sources/refus.rs`) pour toutes les routes : 401 « Token expired » = clé expirée, 401 autre =
  clé invalide, 403 = clé sans les droits nécessaires ; le motif court de Bright Data est affiché, jamais la
  clé. Sans réseau, seul le format est vérifié et l'écran l'indique.
- Test Gmail : LOGIN puis LOGOUT IMAP, rien n'est lu ni déposé.

## Collecte paramétrable

- **Recherche web (gratuite, par défaut)** : requête « mots-clés lieu (site:… OR inurl:offre …) », 1 à 3
  pages de résultats (`brd_json=1`, s'arrête dès qu'il y a assez d'annonces), tri par l'adresse (annonce
  individuelle seulement), lecture Markdown de chaque annonce (30 000 caractères au plus). Un format de
  résultats inattendu est une erreur, jamais « aucun résultat ». Zone Web Unlocker réglée dans l'écran.

- Critères (`Recherche`) : mots-clés, lieu, pays, nombre visé (plafond réglable), contrats, fraîcheur, mode
  (`Emploi` / `Freelance` : mots et sites ajoutés à la requête web, « freelance » ajouté aux mots-clés des jeux).
- Sources (`ChoixSource`) : `web`, `linkedin`, `indeed`, `brightdata` (Glassdoor), `demo`. Plusieurs sources
  réelles se lancent à la suite ; une erreur sur l'une est notée, les autres continuent. Les jeux de données
  partagent un adaptateur (`ScraperBrightData`) et diffèrent par un trait `JeuDonnees` (entrée envoyée,
  lecture d'une offre, offre close) : `jeux/linkedin.rs`, `jeux/indeed.rs`, `jeux/glassdoor.rs`. Identifiants
  réglables, vérifiés dans le catalogue officiel `https://docs.brightdata.com/scrapers.json`.
- Crédits : 1 par offre livrée pour les jeux (offre gratuite :
  `https://docs.brightdata.com/general/account/billing-and-pricing/free-tier`). `BudgetCredits` réserve le
  nombre demandé avant le lancement, rend tout si le lancement échoue, puis corrige au nombre livré. Compteur
  par source et par mois (`credits.AAAA-MM.<source>`), plafond mensuel commun (1 000 par défaut).
- Autorisation (`collecte/autorisation.rs`) : un agent est refusé sur une source réelle sauf option
  `agent_sans_confirmation` ; toute collecte au-delà du plafond est refusée ; au-delà des crédits gratuits
  restants (relevé réel, sinon compteur local sur 5 000), l'humain confirme et l'agent est refusé.
- Relevé réel (`consommation.rs` + `sources/consommation.rs`) : `GET /zone/cost` (fin de période exclue, champ
  absent = inconnu) et `GET /trials/free_tier` (clé Admin ou Finance), gardé 15 min (1 min après un échec).
- Envoyé à Bright Data (jeu Glassdoor `discover_by_keyword`) : `{"input":[{keyword, location, country}],
  "limit_per_input": n}`. Le jeu n'a ni rayon ni type de contrat ; `date_posted` existe mais ses valeurs ne
  sont pas documentées et les données n'ont pas de champ date : la fraîcheur est refusée plutôt qu'inventée.
- Contrat : filtré **après coup** sur le texte (une offre qui ne mentionne aucun contrat est gardée).
- Démo : les critères filtrent localement le snapshot (« hors recherche » compté).
- Fiche du profil (`tamis-domaine/src/fiche/`) : extraction par règles à chaque import de CV, proposition de
  l'agent (`proposer_profil`) et corrections du candidat fusionnées par origine (le candidat gagne toujours) ;
  chaque valeur dit si ses mots figurent dans le CV.
- Historique : chaque collecte garde critères, résumé, offres, nouvelles, coût, auteur.

## Documents

- Identifiants : `cv-base-N` (versions du CV importé), `cv-<offre>` et `lettre-<offre>` (brouillon).
- États : actuel / ancien (CV de base), brouillon / déposé dans Gmail / envoyé (selon la carte).
- Aperçu : diff ligne à ligne (LCS) puis mot à mot pour les lignes proches ; alertes du contrôle
  anti-invention recalculées à la lecture.
- Modifier le CV de base = nouvel import (nouvelle version, les anciennes restent). Supprimer un brouillon
  remet la carte « Brouillon prêt » en « Gardées » et prévient si le brouillon est déjà dans Gmail
  (la suppression locale ne touche pas Gmail). Le CV de base ne se supprime pas.
- Téléchargement Markdown ou texte ; PDF par l'impression du navigateur (feuille `@media print`), aucun
  générateur PDF côté serveur.

## Interface web (`web/`)

`index.html` + `css/` (base, en-tête, tableau, filtres, détail, panneaux, vues, réglages, collecte, documents, tactile = mobile et cibles 44 px) +
`js/` en modules ES : `api`, `format`, `filtres` (barre de filtres du tableau, gardée dans le navigateur), `icones` (icônes en trait, une seule famille, aucun émoji), `compteur`, `tableau` (glisser-déposer), `detail` (profil recherché ↔
profil du candidat), `brouillon`, `profil`, `activite`, `theme`, `vues` (navigation Tableau / Documents /
Réglages, bandeau, fenêtre de confirmation), `reglages`, `collecte`, `documents`, `apercu`, `main`
(rafraîchissement du tableau toutes les 5 s : on voit l'agent travailler).

## Tests

`cargo test --workspace` (≈ 200 tests) : règles du domaine, porte, pré-filtre, diff, MIME, IMAP contre un faux
serveur (dépôt et test de connexion), Bright Data contre un serveur simulé (format du corps, test de clé),
chiffrement aller-retour (aucun clair dans la base ni le WAL, clé en 600, relecture après redémarrage),
aucun secret dans les réponses ni les journaux, journal en français correct (sujet séparé du verbe, accords,
aucun « (s) », aucune double espace, aucun émoji dans l'interface), garde des réglages, collecte avec critères et confirmation,
cycle de vie des documents, recette sur les **20 vraies offres**, MCP et routes HTTP, et une garde anti-fuite
sur les fichiers livrés.
