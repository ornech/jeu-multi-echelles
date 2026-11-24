# Plan de code : banc G1, mesure M12 (crate `g1_storage`)
<!-- PROVISIONAL(g1-storage): plan de code du banc de stockage, supprimé avec le crate ; sortie : décision acceptée sur le schéma du FactLog durable -->

- Statut : **à valider par JF** (aucune ligne de code avant sa réponse, CLAUDE.md)
- Date : 2026-11-24
- Porte visée : G1
- Réalise l'étape 2 de l'enchaînement de `specs/noyau/banc-g1-stockage.md` §11 (validée le 2026-11-24). Ce plan ne modifie ni cette spécification, ni la règle `@wip` M12 du `.feature`, ni une décision acceptée, ni le noyau, ni le monde jouet, ni `crates/g1_bench`.
- Identifiants `BS-I` et `BS-T` : ceux de la spécification ; ce plan n'en crée pas. Les choix du plan sont notés `P1`, `P2`… (§9).

## 1. Relevés datés (2026-11-24)

| Élément | Valeur relevée | Source | Statut |
| --- | --- | --- | --- |
| Crate `postgres` | **0.19.14**, publiée le 2026-06-12 ; édition 2024, rust 1.85 minimum ; enveloppe synchrone de `tokio-postgres ^0.7.18` | crates.io | RÉEL (relevé du jour) |
| Version PostgreSQL « Current » | **19.0**, sortie le 2026-11-19 (autres versions maintenues : 18.7, 17.12, 16.16, 15.20) | page de versions de postgresql.org | RÉEL (relevé du jour) |
| Étiquette d'image | **`postgres:19.0-trixie`** (variante Debian) ; `latest` désigne aussi 19.0 mais flotte | Docker Hub, étiquettes de l'image officielle | RÉEL (relevé du jour) |
| Point de montage des données | **`/var/lib/postgresql`** pour la version 18 et plus (`PGDATA` : `/var/lib/postgresql/19/docker`) ; `/var/lib/postgresql/data` jusqu'à 17 | page Docker Hub de l'image | RÉEL (relevé du jour) |

À signaler : 19.0 n'a que cinq jours ; j'applique à la lettre la règle de JF (Q3 : dernière version « Current »). La variante `trixie` est mon choix (P1) ; `bookworm` ou `alpine` sont possibles, la mesure de stockage pouvant dépendre du système de fichiers de l'hôte plus que de l'image. Aucune de ces valeurs n'est écrite ailleurs que dans ce plan, le `Cargo.toml` et le rapport. Les versions ne sont ni sourcées dans `sources.bib` ni vérifiées : ce sont des relevés, pas des citations.

## 2. Architecture du crate

`crates/g1_storage`, membre de l'espace de travail (`crates/*`), édition 2024, format et lints comme les autres crates. Dépendances :

| Dépendance | Version | Rôle |
| --- | --- | --- |
| `kernel`, `toy-world` | chemin | faits réels : `toy_world::run_region`, `Fact::canonical_bytes`, `Fact::hash` |
| `postgres` | **`=0.19.14`** | accès à la base (transactions, `COPY`) |
| `sha2` | `0.11.1` (celle du noyau) | SHA-256 des octets relus, recalculé dans le banc |
| `serde_json` | `1.0.154` (celle du banc) | profil et rapport |

Pas d'autre dépendance (analyse des arguments à la main : un seul argument). Le noyau ne dépend pas du crate (BS-I3) ; `crates/g1_bench` n'en dépend pas non plus et ne dépend pas de lui (P2).

| Module | Contenu | Accès base ? | Tests |
| --- | --- | --- | --- |
| `profile` | lecture et validation du profil de stockage (§4) | non | BS-T09 |
| `grid` | les 72 combinaisons, produit des cinq paramètres, dans un ordre fixe | non | BS-T09 |
| `facts` | octets canoniques de chaque région produits par `run_region`, empreinte | non | BS-T14 |
| `sql` | fonctions pures qui rendent le texte SQL (schéma, insertion, `COPY`, tailles) ; valeurs toujours en paramètres liés | non | BS-T15 |
| `batching` | découpage d'un tick en lots d'`INSERT` sous la limite de paramètres | non | BS-T16 |
| `target` | validation de l'URL : boucle locale, base `g1_bench` ; l'URL n'est jamais recopiée (BS-I5) | non | BS-T05, T06 |
| `verify` | comparaison octets écrits / relus, premier fait différent, classement du témoin `jsonb` | non | BS-T08, T17 |
| `report` | assemblage du rapport JSON et du résumé Markdown, sans champ de conclusion | non | BS-T12 |
| `db` | connexion, création du schéma, exécution d'un tick, relevés de la base (`server_version`, réglages, transactions, tailles) | **oui** | BS-T07, T10, T11, T13 |
| `runner` | boucle de la grille, répétitions, fils, aller-retour hors durée | oui | BS-T10, T11, T14 |
| `main.rs` | arguments, variables d'environnement, code de retour | oui | scénarios |

Les modules sans accès à la base sont les seuls testés par `verifier.sh` ; `db` et `runner` ne contiennent aucune logique de décision que `sql`, `batching`, `verify` ou `target` n'aient déjà testée.

## 3. Interface avec `g1_bench` (P2)

La spécification (§8) demande de réutiliser le banc par son interface publique et de dire **avant** le code si elle ne suffit pas. Constat : `g1_bench` ne donne pas les octets canoniques par région (`run_level` ne les expose pas) ; `machine()` et `command()` sont privées ; `version()` est publique ; `Profile::from_json` exige 5 répétitions, la spécification en exige 3.

Choix : **aucune modification de `g1_bench`**. `g1_storage` produit les faits directement par `toy_world::run_region` (même moteur, mêmes octets, BS-I7) et lit lui-même le commit par `git` (`version.modified`, `version.reproducible`, mêmes noms de champs que `g1_bench::version()`) et la machine (copie de quelques lignes de `/proc`). Coût : environ 30 lignes dupliquées. Avantage : pas de lot séparé (BG-I1), pas de modification du banc validé, pas de cycle de dépendances. L'alternative (rendre `machine()` et `version()` réutilisables dans le banc) demande un commit séparé et l'accord de JF ; elle reste possible sans refaire le reste.

Conséquence sur `tools/garde_monde_jouet.sh` : son point 2 interdit à tout crate sauf `toy-world` et `g1_bench` de faire référence au monde jouet. **`g1_storage` doit y être ajouté à l'exception**, avec un test dans `tests/tools/` ; c'est une modification d'outil, pas de règle du jeu, et elle est faite dans le commit du contrôle de dépôt (§6, étape 1).

## 4. Profil de stockage (`tests/g1-storage/stockage-p1.json`)

Marque `PROVISIONAL(g1-storage)` dans un champ `_provisional` (comme `tests/toy-world/small.json`). Aucune valeur codée en dur dans le crate : tout vient du profil.

| Champ | Contenu | Statut |
| --- | --- | --- |
| `name` | `stockage-p1` | — |
| `params` | paramètres du monde jouet (`Params`, mêmes champs que `tests/g1-bench/p1-petit.json`) : **au moins 16 régions**, graine, ticks, détenteurs | CHOIX FICTIF (provisoire), monde jouet |
| `repetitions` | 3 | DÉCISION DE CONCEPTION (Q4) |
| `facts_target` | nombre de faits écrits par exécution, identique dans les 72 combinaisons : **valeur fixée par JF après l'essai court** | à fixer par JF |
| `grid` | listes des cinq paramètres : formes, organisations, écritures, validations, régions parallèles | DÉCISION DE CONCEPTION |
| `copy_format` | `binary` (P3) | DÉCISION DE CONCEPTION |
| `insert_parameter_limit` | limite de paramètres liés par `INSERT` | à relever (P4) |

Le nombre de faits **exact** d'une exécution est celui que produit le monde jouet avec ces paramètres : le crate écrit les faits des régions dans l'ordre, jusqu'à `facts_target`, en coupant à la fin d'un tick de région (jamais au milieu), et rapporte le nombre réel (M12c). Le profil est refusé s'il compte moins de 16 régions, moins de 3 répétitions, ou si la grille ne donne pas 72 combinaisons (BS-T09).

**Essai court** (avant que JF fixe `facts_target`) : le même programme avec `--short-trial`, qui exécute **une** répétition de chacune des 72 combinaisons sur un petit nombre de faits donné en argument, et imprime la durée totale et la durée par combinaison. Il écrit un rapport marqué « essai court, non retenu » ; ses mesures ne servent pas. L'essai tourne avec la même base jetable du §8.

## 5. Choix techniques

- **P3 Format de `COPY` : binaire.** Le texte impose l'échappement des octets (`bytea` en hexadécimal, `json` avec ses barres obliques inverses) et change donc ce qui est écrit ; le binaire envoie les octets sans transformation, ce qui sert BS-I1. Le rapport donne le format. Coût : le binaire est plus strict sur les types ; `postgres` offre `BinaryCopyInWriter`. Si JF préfère le texte, un seul module (`sql`) change.
- **P4 Limite de paramètres** : 65 535 pour un `INSERT` (limite du protocole, nombre de paramètres sur 16 bits). Le profil la porte ; `batching` l'utilise : lignes par lot = limite ÷ 4 colonnes. Ce choix de 4 colonnes suit le schéma de mesure de la spécification (§3).
- **P5 Forme `json`** : la colonne reçoit le texte canonique tel quel (UTF-8 des octets canoniques). Si les octets canoniques ne sont pas de l'UTF-8 valide, le fait est écrit en `bytea` seulement et le banc le signale (la spécification ne le prévoit pas ; à constater au premier essai, pas à supposer).
- **P6 Fils** : un fil par région écrite en parallèle, `std::thread` et une connexion par fil ; chaque région est écrite par un seul fil. Les durées sont lues par `std::time::Instant` dans le banc seulement.
- **P7 Aller-retour** : après chaque répétition, une connexion de relecture lit `body` dans l'ordre (`region`, `tick`, `sequence`) ; `verify` compare octet par octet puis SHA-256 ; l'écart donne l'identifiant du premier fait différent. Le témoin `jsonb` passe par le même chemin, avec un classement différent.
- **P8 Réinitialisation** : avant chaque répétition, `DROP SCHEMA IF EXISTS g1_storage CASCADE` puis création (BS-I6) ; une répétition ne voit donc jamais les données d'une autre. Les tailles sont lues après l'écriture : `pg_table_size`, `pg_indexes_size`, ramenées au million.
- **P9 Transactions** (BS-I8) : relevées dans `pg_stat_database.xact_commit` avant et après, en retranchant les transactions du banc lui-même (création du schéma, relevés). Un test avec base (BS-T11) vérifie le compte.
- **P10 Aucune journalisation d'URL** : toute erreur de connexion est réécrite par `target` avec l'hôte, le port et la base, sans identifiant ni mot de passe (BS-I5). Le mot de passe est lu dans `G1_PG_URL` et jamais copié ailleurs que dans l'appel de connexion.

## 6. Ordre de réalisation et tests

Chaque étape : écrire le test d'abord (rouge), le code ensuite (vert), `bash tools/verifier.sh`, commit sans poussée.

| Étape | Contenu | Tests | Remarque |
| --- | --- | --- | --- |
| 1 | `tools/garde_stockage.sh`, `tests/tools/test_garde_stockage.py`, branchement dans `verifier.sh` ; ajout de `g1_storage` à l'exception de `garde_monde_jouet.sh` et à son test | BS-T01 à BS-T04 | modèle : `garde_banc.sh` et `test_garde_banc.py`. Le contrôle doit réussir sur un dépôt sans crate ni profil. |
| 2 | squelette du crate : `Cargo.toml`, `lib.rs`, marque ; profil `stockage-p1.json` avec `facts_target` provisoire | BS-T01 (passe) | `facts_target` du profil est une valeur d'essai, marquée comme telle, remplacée par celle de JF |
| 3 | `profile`, `grid`, `target` | BS-T09, T05, T06 | sans base |
| 4 | `sql`, `batching` | BS-T15, T16 | sans base ; le texte SQL attendu est comparé en entier |
| 5 | `verify` | BS-T08, T17 | sans base |
| 6 | `facts`, `report` | BS-T12 | sans base ; BS-T14 est le test avec base du même contrôle d'octets |
| 7 | `db`, `runner`, `main.rs` | BS-T13 (sans base : base injoignable) ; BS-T07, T10, T11, T14 (avec base, `#[ignore]`) | lancés à la main avec la commande du §8 |
| 8 | essai court, rapport à JF avec la durée de la grille | — | JF fixe `facts_target` |
| 9 | première exécution complète ; rapport JSON et résumé Markdown dans `docs/` | — | le rapport décrit, ne conclut pas |

Une seule étape n'est pas sans base côté logique : l'étape 7. Les tests avec base portent l'attribut `#[ignore]` et refusent de s'exécuter sans `G1_PG_URL` (échec clair, jamais un succès silencieux).

**Tests de `verifier.sh`** : la boucle existante du script lance `fmt`, `clippy`, `--lib` et les tests d'intégration du crate ; les tests sans base sont donc dans `src/` (`#[cfg(test)]`) et dans `tests/*.rs` sans `#[ignore]`. Les tests `#[ignore]` ne sont pas lancés par `verifier.sh` (il ne passe pas `--include-ignored` hors `duration.rs`). BS-T03 le contrôle.

**Scénarios `@wip` de M12** : la règle reste dans `crates/g1_bench/tests/features/banc_g1.feature`, **non modifiée**. Leurs définitions d'étapes seront écrites dans `crates/g1_storage/tests/acceptance.rs` (`harness = false`, cucumber) qui lit ce `.feature` en ne gardant que la règle M12. Elles ne tournent pas dans `verifier.sh` tant qu'elles ont besoin d'une base : la suite `@wip` mesure l'avancement sans bloquer. Question Q-P3 ci-dessous.

## 7. Rapport

Un fichier JSON canonique par exécution complète, écrit sous `docs/` (nom : `rapport-banc-g1-stockage-<date>.json`), plus `docs/rapport-banc-g1-stockage-<date>.md` (résumé en tableaux). Champs :

| Champ | Contenu |
| --- | --- |
| `profile` | le profil lu, tel quel |
| `machine`, `version` | comme `g1_bench` ; `version.modified`, `version.reproducible`, `commit` |
| `database` | étiquette et empreinte de l'image déclarées par l'environnement, `server_version` lue sur la base, les six réglages de BS-I2 |
| `copy_format`, `facts_written` | format de `COPY` utilisé, nombre réel de faits |
| `combinations` | une entrée par combinaison : les cinq paramètres, répétitions, médiane, minimum et maximum de M12a, M12b (médiane et maximum), M12c (table, index, par million), M12d, état (retenue, échouée avec premier fait différent) |
| `witness_jsonb` | classement (« écart attendu » ou « écart attendu absent »), hors `combinations` |
| `dispersion` | combinaisons dont le maximum dépasse de plus de 20 % le minimum (comme le banc) |

Aucun champ de verdict, de conclusion, de recommandation (BS-T12 le teste sur les noms de champs). Aucun autre calcul que ceux des mesures ; la comparaison aux cibles de la feuille de route n'est pas faite ici (non-objectif de la spécification).

## 8. Commandes pour JF (version 19, mise en œuvre de `banc-g1-stockage.md` §8)

La spécification a laissé le point de montage « à vérifier ». Pour 19.0 il est `/var/lib/postgresql` et non `/var/lib/postgresql/data` ; la commande du §8 de la spécification ne convient donc pas telle quelle. Je ne modifie pas la spécification validée sans l'accord de JF (Q-P2) ; voici les commandes corrigées, à copier-coller (relevé du 2026-11-24 ; l'étiquette est la seule valeur à adapter si JF choisit une autre variante).

Lancer :

```bash
export G1_PG_IMAGE="postgres:19.0-trixie"
export G1_PG_PASSWORD="$(openssl rand -hex 16)"
docker pull "$G1_PG_IMAGE"
export G1_PG_IMAGE_DIGEST="$(docker image inspect --format '{{index .RepoDigests 0}}' "$G1_PG_IMAGE")"
docker run -d --name g1-storage-pg -e POSTGRES_PASSWORD="$G1_PG_PASSWORD" -e POSTGRES_DB=g1_bench -p 127.0.0.1:55432:5432 -v g1-storage-data:/var/lib/postgresql "$G1_PG_IMAGE"
until docker exec g1-storage-pg pg_isready -h 127.0.0.1 -U postgres -d g1_bench -q; do sleep 1; done
export G1_PG_URL="postgres://postgres:${G1_PG_PASSWORD}@127.0.0.1:55432/g1_bench"
```

Arrêter et tout effacer : identique au §8 de la spécification (`docker stop`, `docker rm`, `docker volume rm g1-storage-data`, `unset …`).

Lancer l'essai court, puis la mesure (jamais par `verifier.sh`) :

```bash
cargo run --release -p g1_storage -- --profile tests/g1-storage/stockage-p1.json --short-trial 2000
cargo run --release -p g1_storage -- --profile tests/g1-storage/stockage-p1.json
cargo test --release -p g1_storage -- --ignored
```

## 9. Choix faits seul (à signaler) et questions pour JF

Choix que je tranche (aucune règle, valeur du monde ni décision acceptée touchée) : **P1** variante `trixie` ; **P2** aucune modification de `g1_bench`, copie locale de `machine()` et du relevé du commit ; **P3** `COPY` binaire ; **P4** limite de 65 535 paramètres et 4 colonnes ; **P5** forme `json` = texte canonique tel quel ; **P6** un fil par région ; **P7** relecture sur une connexion distincte ; **P8** schéma recréé avant chaque répétition ; **P9** transactions relevées dans `pg_stat_database` ; **P10** erreurs de connexion sans identifiant. Dépendance nouvelle `sha2` (version du noyau).

Questions fermées :

- **Q-P1** Plan de code validé (crate `g1_storage`, modules du §2, profil du §4, étapes du §6, rapport du §7) : oui / non.
- **Q-P2** Aligner le §8 de `banc-g1-stockage.md` (point de montage `/var/lib/postgresql` pour 19.0, étiquette `postgres:19.0-trixie`) sur ce plan, modification d'une spécification que vous avez validée : oui / non (sinon le plan seul fait foi pour les commandes).
- **Q-P3** Les définitions d'étapes des scénarios `@wip` M12 dans `crates/g1_storage/tests/acceptance.rs`, hors `verifier.sh` : oui / non.
- **Q-P4** `COPY` en binaire (P3) et variante `trixie` (P1) : oui / non.
- **Q-P5** Exception de `g1_storage` dans `tools/garde_monde_jouet.sh` (§3), modification de l'outil de la décision du monde jouet : oui / non.
