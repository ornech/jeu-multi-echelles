# Compléments au banc de stockage G1 (M12) : témoin autovacuum, support déclaré, installation native
<!-- PROVISIONAL(g1-storage): compléments du banc de stockage, supprimés avec le crate ; sortie : décision acceptée sur le schéma du FactLog durable -->

- Statut : **proposé**, ajout demandé par JF le 2026-11-24 dans un fichier séparé (la spécification et le plan sont à moins de 20 mots du plafond).
- Ce fichier ne modifie ni `banc-g1-stockage.md`, ni son plan, ni la règle `@wip` M12, ni une décision acceptée.

## 1. Autovacuum : mesure et témoin

- Pendant la mesure, l'autovacuum est désactivé sur les tables de mesure (`autovacuum_enabled = false`, choix P9 du plan) : la mesure ne doit pas dépendre d'un processus de fond dont le déclenchement n'est pas maîtrisé.
- Conséquence : le coût réel est sous-estimé. Le rapport l'écrit en toutes lettres : « coût réel sous-estimé : l'autovacuum est désactivé pendant la mesure ».
- Pour connaître l'écart, une combinaison témoin hors grille est mesurée avec l'autovacuum actif : forme `bytea`, table unique, `COPY` par tick, validation synchrone, 16 fils (ramenés au nombre de régions s'il est inférieur). Elle suit le même nombre de répétitions que la grille.
- Le témoin n'entre dans aucune médiane de la grille. Le rapport donne ses mesures sans conclure, comme pour le témoin `jsonb` (BG-I5).
- Statut : DÉCISION DE CONCEPTION, provisoire ; remplaçable sans toucher au reste.

## 2. Support déclaré du stockage

- Le support est relevé sur la machine (`df`, `/sys/block`) ; le profil en porte une valeur déclarée de repli. Le rapport indique l'origine de chaque valeur (relevé, déclaré, non lisible) ; la lecture automatique prime sur la déclaration.
- Valeur déclarée pour la machine de JF (2026-11-24) : PostgreSQL natif, répertoire de données `/var/lib/postgresql/19/main`, ext4 sur `/dev/nvme0n1p2`, SSD NVMe SAMSUNG MZVL2512HCJQ-00BH1, disque du système, Ubuntu 22.04.5 LTS.
- Statut : FICTION DOCUMENTÉE sans objet ; valeur de la machine, DÉCISION DE CONCEPTION.

## 3. Installation native de PostgreSQL (2026-11-24 : Docker remplacé par une installation native, décision de JF)

Installation par le paquet PGDG `postgresql-19` (dépôt apt de postgresql.org, à configurer d'après sa page d'installation), compte non superutilisateur `g1_bench` propriétaire de la base `g1_bench`. L'installation de production n'est pas décidée.

```bash
sudo apt install postgresql-19
pg_lsclusters
sudo -u postgres createuser --pwprompt g1_bench
sudo -u postgres createdb --owner g1_bench g1_bench
```

`pg_lsclusters` doit lister `19 main 5432 online` (répertoire `/var/lib/postgresql/19/main`). Si le paquet n'a créé aucune instance, la créer : `sudo pg_createcluster 19 main --port=5432` puis `sudo pg_ctlcluster 19 main start`. Si une autre version occupe déjà le port 5432, choisir un autre port pour la 19 (`--port=5433`) et le reporter dans la clé `port` du fichier de configuration.

Fichier de configuration (hors dépôt, droits 0600), sans éditeur interactif, mot de passe lu sans écho :

```bash
mkdir -p ~/.config/sillage
read -r -s -p "Mot de passe g1_bench : " G1_PW; echo
printf '{"host":"127.0.0.1","port":5432,"dbname":"g1_bench","user":"g1_bench","password":"%s"}\n' "$G1_PW" > ~/.config/sillage/g1-storage.json
unset G1_PW
chmod 600 ~/.config/sillage/g1-storage.json
```

Essai court : `cargo run --release -p g1_storage -- --profile tests/g1-storage/stockage-p1.json --short-trial 2000` (chemin différent : option `--pg-config <chemin>`).

Le rapport donne `server_version` ; elle doit commencer par `19.0`. Les tables du banc sont dans le schéma `g1_storage` de la base `g1_bench` (pas dans `public` de la base `postgres`) ; elles sont recréées à chaque combinaison et seules celles de la dernière subsistent.

Arrêter ou désactiver le service quand le banc ne sert pas :

```bash
sudo systemctl stop postgresql
sudo systemctl disable postgresql
```

Pour le relancer : `sudo systemctl enable --now postgresql`.

## 4. Cible de faits, essais ignorés, schémas des tests (retour de JF du 2026-11-24)

- **Cible de faits** : `facts_target` vaut 50 000 dans `tests/g1-storage/stockage-p1.json`, fixée par JF le 2026-11-24 après l'essai court réel sur PostgreSQL 19.0 natif : 67 s pour 2 000 faits et 1 répétition ; mesure complète estimée à environ 1 h 25 avec 3 répétitions. Statut : DÉCISION DE CONCEPTION. Elle remplace la valeur d'essai de 20 000.
- **Tests sur la base** : `cargo test --release -p g1_storage -- --ignored`. Le banc d'acceptation ignore les options de libtest qu'il ne connaît pas (`--ignored`, `--include-ignored`, `--nocapture`, `--test-threads`). Les tests de la base se lancent en parallèle : chacun travaille dans un schéma à lui, `g1_storage_t_<nom du test>_<empreinte>`, jamais dans `g1_storage`, sans dépendre de `--test-threads=1`. Ces schémas sont jetables : un test (ou un scénario) qui réussit supprime son schéma (`DROP SCHEMA ... CASCADE`) ; un test qui échoue le garde pour examen. Pour supprimer ceux qui restent d'exécutions antérieures : `psql -h 127.0.0.1 -p 5432 -U g1_bench g1_bench` puis `SELECT format('DROP SCHEMA %I CASCADE', nspname) FROM pg_namespace WHERE nspname LIKE 'g1\_storage\_t\_%' \gexec`.
- **BS-T11** : le compte du banc est la valeur rapportée et doit égaler le nombre annoncé (faits ou ticks). Le recoupement par identifiants de transaction est une borne, non une égalité : serveur ≥ banc, et écart ≤ nombre d'instructions autres que `COMMIT` envoyées par le banc pendant l'écriture (`BEGIN`, écritures, `ROLLBACK`), comptées par lui. Un `COMMIT` sauté par le banc est détecté par l'écart au nombre annoncé.
- **Ligne M12** : « M12 non lancés : N scénario(s) » compte les scénarios M12 réellement exclus.
