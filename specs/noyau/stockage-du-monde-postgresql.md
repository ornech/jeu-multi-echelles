# Composant : stockage des données du monde dans PostgreSQL

- Statut : validée par JF le 2026-11-27 ; noms techniques passés de `jdme` à `sillage` à sa demande le même jour (`docs/decisions/2026-11-27-nom-du-jeu-sillage.md`)
- Date : 2026-11-27
- Porte visée : G2 (préalable à la version 2 de l'outil d'observation)
- Décision servie : `docs/decisions/2026-11-27-donnees-du-monde-dans-postgresql.md` (proposée)
- Suppose : `specs/noyau/monde-de-reference.md` (tables, schémas de table, chargeur)

## 1. Objet

Tirer des fichiers JSON suivis par git les tables PostgreSQL du catalogue et du monde de référence, et faire lire ces tables par le serveur de jeu et l'outil d'observation au lancement.

Hors périmètre : support durable du FactLog, données astronomiques, installation de production, hôte distant, modification des données en cours de partie, chargement du marché (spécification suivante).

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| aucune donnée du monde dans le code | `CLAUDE.md` | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| stockage des données du monde | décision servie | idem |
| le noyau n'a aucun accès au stockage | décision servie, §2 | `docs/decisions/2026-11-24-support-du-journal-postgresql.md` (proposée) |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | dossier de données | la racine : schémas de table, catalogue, monde de référence, paramètres |
| entrée | connexion | fichier de configuration hors dépôt : hôte, port, base, utilisateur, mot de passe ; `--pg-config`, sinon `$XDG_CONFIG_HOME/sillage/world.json` |
| sortie | définition des tables | `schemas/sql/monde.sql`, engendré et suivi par git |
| sortie | base | schéma PostgreSQL `monde` |
| sortie | sources du chargeur | la même structure en mémoire que la lecture des fichiers |

### 3.1 Définition des tables

`tools/build_world_sql.py` écrit `schemas/sql/monde.sql` à partir des seuls schémas de `schemas/tables/`, eux-mêmes engendrés du MLD. `--check` échoue si le fichier n'est pas à jour ; `tools/verifier.sh` l'appelle.

| Dans le schéma de table | Dans PostgreSQL |
| --- | --- |
| une table | une table `monde.<table>` |
| propriété entière | `bigint`, contrainte « ≥ 0 » |
| propriété chaîne | `text`, contrainte « non vide » |
| propriété obligatoire | `not null` |
| clé primaire (`x-primary-key`, ajoutée au générateur de schémas) | `primary key` |
| `x-references` | clé étrangère, contrôlée à la fin de la transaction |
| `x-unique` | `unique` |
| `x-constraints` (`specs/noyau/controles-des-donnees-du-monde.md`, section 3.1) | `not null`, `unique` ou `check` |

Chaque table porte en plus la colonne `rang`, entière, obligatoire et unique : la position de la ligne dans son fichier.

Deux tables hors MLD : `monde.parametre` (nom, contenu en type `json`, qui conserve le texte) pour les fichiers de `data/monde-reference/parametres/` ; `monde.import` (empreinte SHA-256 de chaque fichier importé et de la définition des tables).

### 3.2 Import

Commande : `cargo run -p world_db -- import --data <racine> [--pg-config <fichier>]`.

1. Lire les fichiers et les contrôler avec les contrôles du chargeur ; au premier refus, la base n'est pas touchée.
2. En **une seule transaction** : supprimer le schéma `monde`, le recréer depuis `monde.sql`, insérer toutes les lignes, les paramètres et les empreintes.
3. Une erreur annule la transaction : la base reste dans son état précédent.

La base est entièrement dérivée : l'import la reconstruit sans condition. Aucune autre commande n'écrit dans la base. L'import et `check` écrivent aussi les signalements de données non chargées (`specs/noyau/controles-des-donnees-du-monde.md`, section 3.4).

`cargo run -p world_db -- check --data <racine>` compare les empreintes de la base à celles des fichiers, fiches de catalogue (`specs/noyau/fiches-de-catalogue.md`) et définition des tables (`schemas/sql/monde.sql`) comprises (choix de JF du 2026-11-27 pour la définition), et sort en erreur en nommant les fichiers ajoutés, retirés ou modifiés.

### 3.3 Lecture au lancement

Le serveur et l'outil d'observation lisent les lignes et les paramètres dans la base. Depuis le 2026-12-03, le serveur lit le monde de départ dans les fichiers et refuse `--pg-config` (`specs/noyau/serveur-sur-le-monde-de-depart.md`, section 2) ; l'outil d'observation garde la base. Les schémas de table restent lus dans le dépôt : ils sont un contrat de format, non une donnée du monde. L'option `--from-files` lit les fichiers, pour les tests et les postes sans serveur ; elle est exclusive de `--pg-config`.

Les lignes sont lues par `rang` croissant ; une colonne nulle est une clé absente. La suite est le chargeur actuel, inchangé : mêmes contrôles, mêmes faits, même point d'entrée d'amorçage. Aucun repli silencieux de la base vers les fichiers : une base injoignable, absente ou incomplète arrête le lancement.

Toutes les tables sont lues dans une seule transaction en lecture, pour qu'un import concurrent ne mélange pas deux états. La connexion est fermée après la lecture.

### 3.4 Organisation du code

Nouveau crate `crates/world_db` (bibliothèque et commande), qui dépend de `crates/world` et du client `postgres` déjà présent dans le dépôt. Le noyau et `crates/world` ne dépendent pas de PostgreSQL. `specs/noyau/structure-du-depot.md` est complétée avec le code.

### 3.5 Refus

| Code | Cas |
| --- | --- |
| `pg_config_unreadable` | fichier absent ou illisible, ou accessible à d'autres que son propriétaire |
| `pg_config_invalid` | champ manquant ou inconnu |
| `pg_remote_host` | hôte hors boucle locale |
| `pg_unreachable` | connexion refusée |
| `pg_world_missing` | schéma `monde` absent |
| `pg_world_incomplete` | table attendue absente |
| `value_out_of_range` | entier au-delà de la capacité de `bigint`, à l'import |
| `pg_query_failed` | ordre refusé par le serveur, désigné par son seul code SQLSTATE (ajouté au codage) |

Les autres refus sont ceux du chargeur. Aucun texte affichable (A12) ; le mot de passe ne figure ni dans un message ni dans un journal d'exécution.

### 3.6 Mise en place sur un poste

Un compte PostgreSQL non superutilisateur `sillage_world`, propriétaire des bases `sillage_world` (jeu) et `sillage_world_test` (tests) ; configuration en droits 0600. À copier-coller depuis la racine du dépôt, une seule fois :

```bash
PW=$(openssl rand -hex 24)
printf "create role sillage_world login password '%s';\n" "$PW" | sudo -u postgres psql -q
sudo -u postgres createdb -O sillage_world sillage_world
sudo -u postgres createdb -O sillage_world sillage_world_test
mkdir -p ~/.config/sillage
for DB in world:sillage_world world-test:sillage_world_test; do
  ( umask 077; printf '{"host":"127.0.0.1","port":5432,"dbname":"%s","user":"sillage_world","password":"%s"}\n' "${DB#*:}" "$PW" > ~/.config/sillage/"${DB%:*}".json )
done
unset PW
```

Puis, à chaque modification des fichiers de données :

```bash
cargo run -p world_db -- import --data .
cargo run -p world_db -- check --data .
```

Tests qui demandent la base : `cargo test -p world_db -- --ignored`.

## 4. Invariants

- **WD-I1** Charger depuis la base ou depuis les fichiers donne les mêmes octets de FactLog.
- **WD-I2** La base n'est écrite que par l'import, en une transaction : on lit l'état précédent ou le nouveau, jamais un mélange.
- **WD-I3** Des données refusées par le chargeur ne sont jamais importées.
- **WD-I4** `monde.sql` découle des seuls schémas de table.
- **WD-I5** Aucun mot de passe ni chaîne de connexion complète dans le dépôt, une sortie ou un message.
- **WD-I6** Ni le noyau ni `crates/world` ne dépendent d'un client de base de données.

## 5. Critères d'acceptation

« Avec base » : le test demande un serveur ; il est marqué ignoré et lancé par `cargo test -p world_db -- --ignored`, sur la base de test seule. `tools/verifier.sh` n'exige aucun serveur.

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| WD-T01 | WD-I1 | Le monde de référence importé puis relu donne le même FactLog que les fichiers. | métamorphique, avec base |
| WD-T02 | WD-I2 | Deux imports successifs donnent le même contenu. | propriété, avec base |
| WD-T03 | WD-I2 | Un import qui échoue à mi-course laisse la base précédente. | négatif, avec base |
| WD-T04 | WD-I3 | Chaque refus du chargeur essayé laisse la base intacte. | négatif, avec base |
| WD-T05 | section 3.2 | `check` nomme un fichier ajouté, retiré ou modifié après l'import, définition des tables comprise. | exemple, avec base |
| WD-T06 | section 3.5 | Schéma absent et table absente arrêtent le lancement avec leur code. | négatif, avec base |
| WD-T07 | WD-I4 | Un `monde.sql` périmé fait échouer le contrôle ; chaque ligne du tableau 3.1 a un exemple. | exemple |
| WD-T08 | section 3.5 | Configuration illisible, trop ouverte, invalide ou distante, et serveur injoignable, sont refusés sans afficher le mot de passe. | négatif |
| WD-T09 | WD-I6 | L'arbre de dépendances du noyau et de `crates/world` ne contient aucun client de base. | propriété |
| WD-T10 | section 3.3 | `--from-files` et `--pg-config` ensemble sont refusés ; sans `--from-files`, une base injoignable ne lit pas les fichiers. | négatif |

## 6. Cas limites

- Table sans fichier : créée vide.
- Référence d'une table vers elle-même (`interface`, `relier`) : contrôlée à la fin de la transaction.
- Entier nul et colonne nulle sont distincts.
- Base importée avant une modification des fichiers : le jeu se lance sur l'ancien état ; seule la commande `check` le signale.

## 7. Questions ouvertes

- Les types non déclarés par le MCD restent `text`. À préciser table par table quand une règle en lira un ; ne bloque aucun test. Exception choisie par JF le 2026-11-27, avant tout usage : les ticks et la date de synchronisation du robot sont des entiers.
- Vérification automatique avec un serveur (intégration continue) : à étudier avec le support durable du FactLog ; ne bloque aucun test.

## 8. Sources

Aucune : composant technique.
