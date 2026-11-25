# Plan de code : banc G1, mesure M12 (crate `g1_storage`)
<!-- PROVISIONAL(g1-storage): plan de code du banc de stockage, supprimé avec le crate ; sortie : décision acceptée sur le schéma du FactLog durable -->

- Statut : **validé par JF le 2026-11-24** (Q-P1 « oui », avec deux ajouts intégrés ; réponses Q-P2 à Q-P5 intégrées, §9). 
- Date : 2026-11-24
- Porte visée : G1
- Réalise l'étape 2 de l'enchaînement de `specs/noyau/banc-g1-stockage.md` §11 (validée le 2026-11-24). Ce plan ne modifie ni cette spécification, ni la règle `@wip` M12 du `.feature`, ni une décision acceptée, ni le noyau, ni le monde jouet, ni `crates/g1_bench`.
- Identifiants `BS-I` et `BS-T` : ceux de la spécification ; ce plan n'en crée pas. Les choix du plan sont notés `P1`, `P2`… (§9).

## 1. Relevés datés (2026-11-24)

| Élément | Valeur relevée | Source | Statut |
| --- | --- | --- | --- |
| Crate `postgres` | **0.19.14**, publiée le 2026-06-12 ; édition 2024, rust 1.85 minimum ; enveloppe synchrone de `tokio-postgres ^0.7.18` | crates.io | RÉEL (relevé du jour) |
| Version PostgreSQL « Current » | **19.0**, sortie le 2026-11-19 (autres versions maintenues : 18.7, 17.12, 16.16, 15.20) | page de versions de postgresql.org | RÉEL (relevé du jour) |
| Installation | **paquet PGDG `postgresql-19`**, installation native (2026-11-24, décision de JF) | décision de JF | DÉCISION DE CONCEPTION |
| Répertoire des données | **`/var/lib/postgresql/19/main`**, ext4 sur `/dev/nvme0n1p2` | machine de JF | RÉEL (déclaré par JF) |

JF a accepté la version 19.0 (2026-11-24 ; variante d'image sans objet depuis le passage au natif). **La mesure sera refaite à la sortie de la 19.1** (réponse de JF) : le rapport de 19.0 reste valable pour sa version, il n'est pas écrasé ; la version est alors relevée de nouveau, avec sa date. Ces valeurs ne sont écrites que dans ce plan, le `Cargo.toml` et le rapport ; ce sont des relevés, pas des citations.

## 2. Architecture du crate

`crates/g1_storage`, membre de l'espace de travail (`crates/*`), édition 2024, format et lints comme les autres crates. Dépendances :

| Dépendance | Version | Rôle |
| --- | --- | --- |
| `kernel`, `toy-world` | chemin | faits réels : `toy_world::run_region`, `Fact::canonical_bytes`, `Fact::hash` |
| `postgres` | **`=0.19.14`** | accès à la base (transactions, `COPY`) |
| `sha2` | `0.11.1` (celle du noyau) | SHA-256 des octets relus, recalculé dans le banc |
| `serde_json` | `1.0.154` (celle du banc) | profil et rapport |

Pas d'autre dépendance. Le noyau ne dépend pas du crate (BS-I3) ; `crates/g1_bench` n'en dépend pas non plus et ne dépend pas de lui (P2).

| Module | Contenu | Accès base ? | Tests |
| --- | --- | --- | --- |
| `profile` | lecture et validation du profil de stockage (§4) | non | BS-T09 |
| `grid` | les 72 combinaisons, produit des cinq paramètres, dans un ordre fixe | non | BS-T09 |
| `facts` | octets canoniques de chaque région produits par `run_region`, empreinte | non | BS-T14 |
| `sql` | fonctions pures qui rendent le texte SQL (schéma, insertion, `COPY`, tailles) ; valeurs toujours en paramètres liés | non | BS-T15 |
| `batching` | découpage d'un tick en lots d'`INSERT` sous la limite de paramètres | non | BS-T16 |
| `pgconfig` | fichier de configuration : droits 0600, boucle locale, base `g1_bench` ; le mot de passe n'est jamais recopié (BS-I5) | non | BS-T05, T06 |
| `verify` | comparaison octets écrits / relus, premier fait différent, classement du témoin `jsonb` | non | BS-T08, T17 |
| `report` | assemblage du rapport JSON et du résumé Markdown, sans champ de conclusion | non | BS-T12 |
| `storage` | support des données : fonctions pures qui lisent les sorties de `df` et de `/sys/block`, avec repli déclaré (§4) ; la commande est lancée par `runner`, pas ici | non | BS-T12 |
| `db` | connexion, création du schéma, exécution d'un tick, relevés de la base (`server_version`, réglages, tailles) ; compte des transactions engagées (P9) | **oui** | BS-T07, T10, T11, T13 |
| `runner` | boucle de la grille, répétitions, fils, aller-retour hors durée | oui | BS-T10, T11, T14 |
| `main.rs` | arguments, variables d'environnement, code de retour | oui | scénarios |

Les modules sans accès à la base sont les seuls testés par `verifier.sh` ; `db` et `runner` ne contiennent aucune logique de décision que `sql`, `batching`, `verify` ou `pgconfig` n'aient déjà testée.

## 3. Interface avec `g1_bench` (P2)

La spécification (§8) demande de réutiliser le banc par son interface publique et de dire **avant** le code si elle ne suffit pas. Constat : `g1_bench` ne donne pas les octets canoniques par région (`run_level` ne les expose pas) ; `machine()` et `command()` sont privées ; `version()` est publique ; `Profile::from_json` exige 5 répétitions, la spécification en exige 3.

Choix : **aucune modification de `g1_bench`**. `g1_storage` produit les faits directement par `toy_world::run_region` (même moteur, mêmes octets, BS-I7) et lit lui-même le commit par `git` (`version.modified`, `version.reproducible`, mêmes noms de champs que `g1_bench::version()`) et la machine (copie de quelques lignes de `/proc`). Coût : environ 30 lignes dupliquées ; pas de lot séparé (BG-I1), pas de modification du banc validé. L'alternative (rendre `machine()` et `version()` réutilisables) demande un commit séparé et l'accord de JF.

Conséquence sur `tools/garde_monde_jouet.sh` : son point 2 interdit à tout crate sauf `toy-world` et `g1_bench` de faire référence au monde jouet. **`g1_storage` doit y être ajouté à l'exception**, avec un test dans `tests/tools/` ; c'est une modification d'outil, pas de règle du jeu, et elle est faite dans le commit du contrôle de dépôt (§6, étape 1).

## 4. Profil de stockage (`tests/g1-storage/stockage-p1.json`)

Marque `PROVISIONAL(g1-storage)` dans un champ `_provisional` (comme `tests/toy-world/small.json`). Aucune valeur codée en dur dans le crate : tout vient du profil.

| Champ | Contenu | Statut |
| --- | --- | --- |
| `name` | `stockage-p1` | — |
| `params` | paramètres du monde jouet (`Params`, mêmes champs que `tests/g1-bench/p1-petit.json`) : **au moins 16 régions**, racine de hasard, ticks, détenteurs | CHOIX FICTIF (provisoire), monde jouet |
| `repetitions` | 3 | DÉCISION DE CONCEPTION (Q4) |
| `facts_target` | nombre de faits écrits par exécution, identique dans les 72 combinaisons : **valeur fixée par JF après l'essai court** | à fixer par JF |
| `grid` | listes des cinq paramètres : formes, organisations, écritures, validations, régions parallèles | DÉCISION DE CONCEPTION |
| `copy_format` | `binary` (P3) | DÉCISION DE CONCEPTION |
| `insert_parameter_limit` | limite de paramètres liés par `INSERT` | à relever (P4) |
| `storage_declared` | repli : `disk_type`, `filesystem`, à remplir si le relevé automatique échoue | déclaré par JF |

Le nombre de faits **exact** d'une exécution est celui que produit le monde jouet avec ces paramètres : le crate écrit les faits des régions dans l'ordre, jusqu'à `facts_target`, en coupant à la fin d'un tick de région (jamais au milieu), et rapporte le nombre réel (M12c). Le profil est refusé s'il compte moins de 16 régions, moins de 3 répétitions, ou si la grille ne donne pas 72 combinaisons (BS-T09).

**Essai court** (avant que JF fixe `facts_target`) : le même programme avec `--short-trial`, qui exécute **une** répétition de chacune des 72 combinaisons sur un petit nombre de faits donné en argument, et imprime la durée totale et la durée par combinaison. Il écrit un rapport marqué « essai court, non retenu » ; ses mesures ne servent pas. L'essai tourne avec la même base jetable du §8.

## 5. Choix techniques

- **P3 Format de `COPY` : binaire.** Le texte impose l'échappement des octets (`bytea` en hexadécimal, `json` avec ses barres obliques inverses) et change donc ce qui est écrit ; le binaire envoie les octets sans transformation, ce qui sert BS-I1. Le rapport donne le format. `postgres` offre `BinaryCopyInWriter`. Si JF préfère le texte, un seul module (`sql`) change.
- **P4 Limite de paramètres** : 65 535 pour un `INSERT` (limite du protocole, nombre de paramètres sur 16 bits). Le profil la porte ; `batching` l'utilise : lignes par lot = limite ÷ 4 colonnes. Ce choix de 4 colonnes suit le schéma de mesure de la spécification (§3).
- **P5 Forme `json`** : la colonne reçoit le texte canonique tel quel (UTF-8 des octets canoniques). Si les octets canoniques ne sont pas de l'UTF-8 valide, le fait est écrit en `bytea` seulement et le banc le signale (la spécification ne le prévoit pas ; à constater au premier essai, pas à supposer).
- **P6 Fils** : un fil par région écrite en parallèle, `std::thread` et une connexion par fil ; chaque région est écrite par un seul fil. Les durées sont lues par `std::time::Instant` dans le banc seulement.
- **P7 Aller-retour** : après chaque répétition, une connexion de relecture lit `body` dans l'ordre (`region`, `tick`, `sequence`) ; `verify` compare octet par octet puis SHA-256 ; l'écart donne l'identifiant du premier fait différent. Le témoin `jsonb` passe par le même chemin, avec un classement différent.
- **P8 Réinitialisation** : avant chaque répétition, `DROP SCHEMA IF EXISTS g1_storage CASCADE` puis création (BS-I6) ; une répétition ne voit donc jamais les données d'une autre. Les tailles sont lues après l'écriture : `pg_table_size`, `pg_indexes_size`, ramenées au million.
- **P9 Transactions** (BS-I8, réponse de JF, Q-P1) : `pg_stat_database` n'est pas mise à jour à chaque transaction, et `pg_stat_force_next_flush()` n'a, au relevé du jour, que des correctifs proposés et non fusionnés pour la 19 : elle n'est pas un contrat documenté, le banc ne s'y fie pas. Le **banc compte lui-même** chaque `COMMIT` qu'il émet (`Tx` dans `db`), comparé au nombre attendu de faits ou de ticks. Recoupement côté serveur dans BS-T11 : consommation d'identifiants de transaction, `pg_snapshot_xmax(pg_current_snapshot())` avant et après (une transaction d'écriture en consomme un exactement) ; `autovacuum_enabled = false` sur les tables de mesure. BS-T11 ne peut donc pas échouer au hasard ; reste un client étranger qui consommerait un identifiant, impossible sur la base jetable seule.
- **P10 Aucune journalisation d'URL** : toute erreur de connexion est réécrite par `pgconfig` avec l'hôte, le port et la base, sans identifiant ni mot de passe (BS-I5). Le mot de passe est lu dans le fichier de configuration et jamais copié ailleurs que dans l'appel de connexion.

## 6. Ordre de réalisation et tests

Chaque étape : écrire le test d'abord (rouge), le code ensuite (vert), `bash tools/verifier.sh`, commit sans poussée.

| Étape | Contenu | Tests | Remarque |
| --- | --- | --- | --- |
| 1 | `tools/garde_stockage.sh`, `tests/tools/test_garde_stockage.py`, branchement dans `verifier.sh` ; ajout de `g1_storage` à l'exception de `garde_monde_jouet.sh` et à son test | BS-T01 à BS-T04 | modèle : `garde_banc.sh` et `test_garde_banc.py`. Le contrôle doit réussir sur un dépôt sans crate ni profil. |
| 2 | squelette du crate : `Cargo.toml`, `lib.rs`, marque ; profil `stockage-p1.json` avec `facts_target` provisoire | BS-T01 (passe) | `facts_target` du profil est une valeur d'essai, marquée comme telle, remplacée par celle de JF |
| 3 | `profile`, `grid`, `pgconfig` | BS-T09, T05, T06 | sans base |
| 4 | `sql`, `batching` | BS-T15, T16 | sans base ; le texte SQL attendu est comparé en entier |
| 5 | `verify` | BS-T08, T17 | sans base |
| 6 | `facts`, `report`, `storage` | BS-T12 (avec le champ `storage`) | sans base ; BS-T14 est le test avec base du même contrôle d'octets |
| 7 | `db`, `runner`, `main.rs` | BS-T13 (sans base : base injoignable) ; BS-T07, T10, T11, T14 (avec base, `#[ignore]`) | lancés à la main avec les commandes du §8. **BS-T07 couvre chaque chemin d'écriture pour chaque forme** (réponse de JF, Q-P4) : trois chemins (un fait par transaction, `INSERT` multi-lignes, `COPY` binaire) × deux formes (`bytea`, `json`) = 6 cas, 1 000 faits chacun, octets et SHA-256 relus égaux à ceux du fait ; le cas `INSERT` multi-lignes force une limite de paramètres basse pour exercer le découpage en lots. |
| 8 | essai court, rapport à JF avec la durée de la grille | — | JF fixe `facts_target` |
| 9 | première exécution complète ; rapport JSON et résumé Markdown dans `docs/` | — | le rapport décrit, ne conclut pas |

Une seule étape n'est pas sans base côté logique : l'étape 7. Les tests avec base portent l'attribut `#[ignore]` et refusent de s'exécuter sans fichier de configuration (échec clair, jamais un succès silencieux).

**Tests de `verifier.sh`** : la boucle existante du script lance `fmt`, `clippy`, `--lib` et les tests d'intégration du crate ; les tests sans base sont donc dans `src/` (`#[cfg(test)]`) et dans `tests/*.rs` sans `#[ignore]`. Les tests `#[ignore]` ne sont pas lancés par `verifier.sh` (il ne passe pas `--include-ignored` hors `duration.rs`). BS-T03 le contrôle.

**Scénarios `@wip` de M12 : jamais d'exclusion silencieuse** (condition de JF, Q-P3). La règle reste dans `crates/g1_bench/tests/features/banc_g1.feature`, **non modifiée**. Leurs définitions d'étapes sont écrites dans `crates/g1_storage/tests/acceptance.rs` (`harness = false`, cucumber), qui lit ce `.feature` et ne garde que la règle M12. Un scénario « exige PostgreSQL » si l'une de ses étapes demande une base jetable (« base PostgreSQL jetable », faits « écrits », relecture) ; sur les huit, les deux scénarios de refus d'adresse (hors boucle locale, base « production ») n'en ont pas besoin et sont lancés. Sans `G1_PG_URL`, le harnais :

1. ne lance pas les scénarios qui exigent PostgreSQL ;
2. imprime une ligne `M12 non lancés : <N> scénario(s) (exige PostgreSQL ; fichier de configuration absent)`, avec N compté par le harnais et non écrit en dur ;
3. donne la commande qui les lance (§8).

`tools/verifier.sh` recopie cette ligne dans sa sortie, juste après la ligne « Acceptation @wip » du crate. Contrôles ajoutés à BS-T03 : (a) le harnais, sans fichier de configuration, imprime la ligne avec le bon compte (test sans base) ; (b) `verifier.sh` la recopie (test de `tests/tools/`, sur un faux harnais) ; (c) la commande du §8 figure dans la documentation. Ces ajouts renforcent BS-T03 sans le changer.

## 7. Rapport

Un fichier JSON canonique par exécution complète, écrit sous `docs/` (nom : `rapport-banc-g1-stockage-<date>.json`), plus `docs/rapport-banc-g1-stockage-<date>.md` (résumé en tableaux). Champs :

| Champ | Contenu |
| --- | --- |
| `profile` | le profil lu, tel quel |
| `machine`, `version` | comme `g1_bench` ; `version.modified`, `version.reproducible`, `commit` |
| `database` | `server_version` lue sur la base, les réglages de BS-I2 |
| `storage` | support du volume : type de disque, système de fichiers ; chaque valeur porte son origine : « relevé », « déclaré » (repli du profil) ou « non lisible » (jamais passée sous silence) |
| `copy_format`, `facts_written` | format de `COPY` utilisé, nombre réel de faits |
| `combinations` | une entrée par combinaison : les cinq paramètres, répétitions, médiane, minimum et maximum de M12a, M12b (médiane et maximum), M12c (table, index, par million), M12d, état (retenue, échouée avec premier fait différent) |
| `witness_jsonb` | classement (« écart attendu » ou « écart attendu absent »), hors `combinations` |
| `dispersion` | combinaisons dont le maximum dépasse de plus de 20 % le minimum (comme le banc) |

Aucun champ de verdict, de conclusion, de recommandation (BS-T12 le teste sur les noms de champs). Aucun autre calcul que ceux des mesures ; la comparaison aux cibles de la feuille de route n'est pas faite ici (non-objectif de la spécification).

## 8. Commandes pour JF

**Base jetable** : les commandes de lancement et d'arrêt sont celles du §8 de `banc-g1-stockage.md`, alignées sur la version 19.0 le 2026-11-24 (Q-P2) ; elles ne sont pas recopiées ici (un fait à un seul endroit).

**Essai court, mesure, tests avec base, scénarios M12** (jamais par `verifier.sh`), service PostgreSQL lancé et fichier de configuration en place :

```bash
cargo run --release -p g1_storage -- --profile tests/g1-storage/stockage-p1.json --short-trial 2000
cargo run --release -p g1_storage -- --profile tests/g1-storage/stockage-p1.json
cargo test --release -p g1_storage -- --ignored
cargo test --release -p g1_storage --test acceptance -- --tags '@wip'
```

Dans l'ordre : essai court (§4), mesure complète, tests `#[ignore]` (BS-T07, T10, T11, T14), scénarios M12 avec base.

## 9. Choix faits seul (à signaler) et questions pour JF

Choix que je tranche (aucune règle, valeur du monde ni décision acceptée touchée) : **P1** variante d'image `trixie` (acceptée, sans objet depuis le passage au natif) ; **P2** aucune modification de `g1_bench`, copie locale de `machine()` et du relevé du commit ; **P3** `COPY` binaire ; **P4** limite de 65 535 paramètres et 4 colonnes ; **P5** forme `json` = texte canonique tel quel ; **P6** un fil par région ; **P7** relecture sur une connexion distincte ; **P8** schéma recréé avant chaque répétition ; **P9** transactions comptées par le banc, recoupées par identifiants de transaction ; **P10** erreurs de connexion sans identifiant. Dépendance nouvelle `sha2` (version du noyau).

Réponses de JF du 2026-11-24 : **Q-P2** oui, §8 de la spécification aligné et source `dockerhubpostgres` ajoutée (`a-verifier`, sans objet depuis le passage au natif) ; **Q-P3** oui, à condition que l'exclusion soit visible (§6) ; **Q-P4** oui pour le `COPY` binaire (et `trixie`, sans objet depuis le natif), avec l'aller-retour sur chaque chemin d'écriture et chaque forme (§6, BS-T07) ; **Q-P5** oui, avec son test, sur le modèle de l'exception de `g1_bench` (§3) ; version 19.0 acceptée, mesure à refaire à la sortie de la 19.1 (§1) ; **Q-P1** oui, avec deux ajouts : support du volume dans le rapport (module `storage`, §7) et P9 sans dépendre des statistiques non synchrones. BS-T11 dit « relevé sur la base » : le compte du banc plus le recoupement serveur le renforcent sans modifier la spécification ; à signaler.

2026-11-24 : Docker remplacé par une installation native, décision de JF (accord explicite pour modifier ce plan). Connexion : fichier de configuration (`--pg-config` ou `$XDG_CONFIG_HOME/jdme/g1-storage.json`), `G1_PG_URL` supprimée ; commandes : compléments §3.
