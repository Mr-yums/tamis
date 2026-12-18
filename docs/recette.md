# Recette du 13/12/2026 — 20 vraies offres, un CV fictif

Données : `exemples/snapshot-glassdoor-lyon-20.json` (20 offres Glassdoor, recherche « développeur python »,
Lyon, collectées une fois avec Bright Data), CV fictif `exemples/cv-ines-garnier.md` (développeuse
Python / data, 5 ans, Lyon). Tri fait par un agent Claude via les outils MCP, comme en usage réel.
Résultat tel qu'obtenu, non arrangé.

## Collecte
20 enregistrements, 20 offres lisibles, 0 sans texte (`job_overview` lu pour les 20), coût d'origine estimé
0,03 $ (20 × 1,50 $ / 1 000, tarif indicatif).

## Pré-filtre sans IA (intitulé)
- **Passent (9)** : Développeur Informatique, Ingénieur DATA (ATIH), Développeur/se Teamcenter,
  Développeur.se Logiciel Scientifique, Ingénieur DevSecOps (Plateforme Data), Data Engineer (Ciril),
  Développeur C++, DATA Engineer (Smile), Ingénieur en Intelligence artificielle.
- **Écartées (11)** : conception instrumentale, Firmware Zephyr, automatisme, R&D électronique haute
  tension, Agression Source Froide, Calcul confirmé, Validation QA mobile, support réseau datacenter,
  Stage simulation numérique (aussi « stage »), SRE, mathématiques appliquées.

## Appréciation par l'agent (12 offres : les 9 + 3 écartées pour montrer le détail)
La porte n'a corrigé aucune citation (0 alerte) : toutes les citations envoyées existaient mot pour mot.

| Offre | Verdict | ✔ / ✖ / ? | Raison principale |
|---|---|---|---|
| Data Engineer – Ciril GROUP | **Gardée** | 6 / 0 / 2 | pipelines, Python, PostgreSQL, tableaux de bord prouvés |
| DATA Engineer – Smile | **Gardée** | 5 / 0 / 2 | ETL/ELT, Spark, Airflow/dbt prouvés ; GCP/Azure à vérifier |
| Ingénieur IA – Infologic | **Gardée** | 4 / 0 / 2 | modèle ML en production prouvé ; NLP à vérifier |
| Ingénieur DATA – ATIH | À vérifier | 5 / 0 / 2 | doute : date limite 11/12/2026 dépassée |
| Ingénieur DevSecOps – Smile | À vérifier | 4 / 0 / 3 | sécurité (cœur du poste) absente du CV |
| Développeur Informatique – D.R.A | À vérifier | 2 / 0 / 1 | informatique industrielle absente du CV |
| Développeur/se Teamcenter | Écartée | 0 / 3 / 1 | Teamcenter (BMIDE, ITK) manquant |
| Logiciel scientifique – GE Vernova | Écartée | 2 / 3 / 0 | C++, méthodes numériques manquants |
| Développeur C++ | Écartée | 2 / 2 / 0 | C/C++ manquants |
| Agression Source Froide – Assystem | Écartée | 1 / 3 / 0 | réacteurs nucléaires, agressions externes |
| Firmware Zephyr – Elsys | Écartée | 1 / 2 / 0 | C/C++ embarqué, Zephyr |
| R&D électronique HT – Elecsyor | Écartée | 1 / 3 / 0 | électronique haute tension |

Bilan : **3 gardées, 3 à vérifier, 14 écartées** (11 pré-filtre dont 3 confirmées par l'agent, + 3 par l'agent).

## Brouillons
Préparés par l'agent pour Data Engineer (Ciril) et Ingénieur IA (Infologic, destinataire tiré de l'offre).
Contrôle anti-invention : 0 alerte pour Ciril ; 2 alertes pour Infologic (« NLP » et « IA » cités dans la
lettre mais absents du CV — vrai : la lettre dit vouloir monter en compétence sur le NLP), à relire.
Dépôt testé **uniquement contre le faux serveur IMAP** (`tamis faux-imap`) : message reçu dans
« [Gmail]/Brouillons » (4 043 octets). Aucun compte Gmail réel n'a été utilisé.

## Garde-fous vérifiés
- L'agent ne peut pas marquer « envoyée » (refus testé).
- Une citation inventée fait passer l'exigence « à vérifier » et n'écarte pas l'offre (test automatique).
- Snapshot privé de `job_overview` → collecte en échec, 20 « sans texte » (test automatique).

# Recette des ajouts du 13/12/2026 — Réglages, Nouvelle collecte, Documents

Aucun appel payant, aucun compte réel : Bright Data contre un serveur simulé, Gmail contre le faux serveur
IMAP local (`tamis faux-imap`).

## Réglages
- Clé Bright Data trop courte → refus de format à l'écran, sans appel. Clé fictive bien formée, serveur
  injoignable → « format seulement (aucun appel) », dit comme tel.
- Gmail : adresse + mot de passe saisis dans l'écran → « Connexion réussie » (LOGIN puis LOGOUT, rien
  déposé). Après enregistrement, l'écran n'affiche que « enregistré · •••• » + 4 derniers caractères.
- Base, WAL et journaux relus après coup : aucun secret en clair ; `cle-secrets` en 600 ; secrets relus
  après redémarrage.
- Variable d'environnement seule → provenance « environnement » affichée ; valeur saisie → prend le dessus.
- Aucune configuration → bandeau discret sur le tableau ; la démo fonctionne.

## Nouvelle collecte
- Démo « data » à Lyon : 3 offres retenues, 17 « hors recherche » sur les 20 du snapshot.
- Recherche enregistrée « Data Lyon », relancée en un clic.
- Bright Data, 50 offres : « ~50 offres ≈ 0,075 $ (estimation) », rien ne part sans « Oui, lancer ».
- Sans clé : « aucune clé Bright Data : ajoute-la dans Réglages ».
- Agent MCP, plafond 0 $ : collecte payante refusée, l'agent est renvoyé vers l'humain.

## Documents
- Bibliothèque : CV de base (version 1), 2 CV adaptés, 2 lettres ; états « Brouillon » et « Déposé dans
  Gmail » ; alertes du contrôle (1 et 2 pour Infologic).
- Aperçu du CV adapté Ciril : 6 lignes ajoutées, 6 retouchées, 17 retirées (masquées par défaut).
- Suppression d'un brouillon déposé : avertissement « il reste dans [Gmail]/Brouillons » ; carte remise en
  « Gardées ».
- Nouvel import du CV → version 2, la version 1 reste consultable.

## Tests
`cargo test --workspace` : 89 réussis, 0 échec (dont le français du journal et l'absence d'émojis). `cargo clippy --workspace --all-targets -- -D warnings` propre.
Captures `docs/captures/10-*`, `11-*`, `12-*`.
