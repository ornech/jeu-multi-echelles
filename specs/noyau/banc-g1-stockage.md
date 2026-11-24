# Composant du noyau : banc G1, mesure M12 « écriture durable dans PostgreSQL »
<!-- PROVISIONAL(g1-storage): schéma de mesure réservé au banc, remplacé par le schéma définitif après décision de JF ; sortie : décision acceptée sur le schéma du FactLog durable -->

- Statut : **à valider par JF** (rédigée le 2026-11-24 sur sa demande ; aucune marque « validée » posée)
- Date : 2026-11-24
- Porte visée : G1
- Prolonge `specs/noyau/banc-g1.md` (validée, **non modifiée** : M12 est écrite ici pour ne pas la dépasser les 3 000 mots, avec l'accord de JF). Aucune décision acceptée n'est modifiée ; la décision `docs/decisions/2026-11-24-support-du-journal-postgresql.md` est proposée.
- Aucune ligne de code n'est écrite tant que cette spécification, sa règle `@wip` et le plan de code ne sont pas validés (CLAUDE.md).
- Identifiants propres : `BS-I` (invariants), `BS-T` (tests), `Q` (questions fermées, §9).

## 1. Objet

Savoir ce que coûte l'écriture durable des faits dans PostgreSQL **avant** d'adopter un schéma définitif. M12 écrit dans une base, sur la machine de référence, les faits réels produits par le banc, selon des combinaisons de paramètres, et mesure le débit, la durée d'écriture d'un tick et la taille sur disque. Elle vérifie que les octets relus donnent exactement la même empreinte. Elle **ne conclut pas** (BG-I5) : ni sur le coût, ni sur le schéma.

Principe de la décision proposée, rappelé : l'état vit en mémoire dans le noyau ; la base ne reçoit que des ajouts et n'est pas lue pendant le jeu ; le noyau n'a aucun accès au stockage ; seul le serveur parlera à PostgreSQL. M12 mesure donc l'écriture, et la relecture seulement pour l'aller-retour (§5).

## 2. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | profil de stockage | fichier de données sous `tests/g1-storage/` : paramètres du monde jouet (régions, détenteurs, ticks, graine), nombre de répétitions, grille du §3 ; **aucune valeur codée en dur** (BG-I3) |
| entrée | connexion | variable d'environnement `G1_PG_URL` (mot de passe inclus), jamais dans un fichier du dépôt ; `G1_PG_IMAGE` et `G1_PG_IMAGE_DIGEST` : l'image déclarée par la personne qui a lancé la base |
| sortie | rapport | un fichier JSON canonique par exécution et un résumé en Markdown dans `docs/` : les mesures du §4, la grille, la machine, la base, le commit |

Les faits sont les **octets canoniques réels** (`Fact::canonical_bytes`) des régions que le banc produit avec le monde jouet, dans l'ordre de chaque région ; leur empreinte est `Fact::hash`, SHA-256 de ces octets. Le banc ne les modifie pas.

## 3. Paramètres croisés

La grille est le produit complet des cinq paramètres, soit 2 × 2 × 3 × 2 × 3 = **72 combinaisons**, chacune répétée au moins 5 fois (même règle que `banc-g1.md` §4 : médiane, minimum, maximum, jamais une valeur isolée).

| Paramètre | Valeurs | Définition |
| --- | --- | --- |
| Forme stockée | `bytea` ; `json` | `bytea` : les octets canoniques tels quels. `json` : le texte canonique dans une colonne `json`, qui conserve le texte reçu [@postgresqljson]. `jsonb` n'est pas mesurée : elle ne conserve ni l'ordre des clés ni le texte (décision proposée, §4). |
| Organisation | table unique ; table partitionnée | Table unique : colonnes `region`, `tick`, `sequence`, `body` ; clé primaire (`region`, `tick`, `sequence`). Table partitionnée : même table, partitionnée par liste sur `region`, une partition par région [@postgresqlpartitioning]. |
| Écriture | une transaction par fait ; une transaction par tick, `INSERT` multi-lignes ; `COPY` par tick | Un tick est un tick de région : tous les faits d'une région portant ce tick. Un `INSERT` multi-lignes dépassant la limite de paramètres du protocole est découpé en `INSERT` successifs **dans la même transaction**. Le format de `COPY` (texte ou binaire) est choisi au plan de code et rapporté. |
| Validation | `synchronous_commit` à `on`, puis à `off` | Réglage de la session, mesuré dans cet ordre [@postgresqlasynccommit]. `off` peut perdre les dernières transactions validées en cas d'arrêt brutal, sans corrompre la base : le rapport le dit, il ne le juge pas. |
| Régions écrites en parallèle | 1 ; 4 ; 16 | Nombre de fils d'écriture, chacun avec sa connexion. Chaque région est écrite par **un seul** fil, dans l'ordre de ses faits ; le nombre total de faits est le même quel que soit ce nombre. |

Le profil a 16 régions au moins, pour que 16 fils aient chacun une région. Le nombre de faits écrits par exécution est une donnée du profil (Q4).

| Valeur | Statut | Source |
| --- | --- | --- |
| Les cinq paramètres et leurs valeurs | DÉCISION DE CONCEPTION | demande de JF du 2026-11-24 |
| 5 répétitions minimum | DÉCISION DE CONCEPTION | `banc-g1.md` §4 |
| Nombre de faits par exécution | DÉCISION DE CONCEPTION (à fixer) | Q4 |

`@simplification` : le schéma de mesure (une table de faits à trois colonnes de clé et un corps) est **provisoire** (`provisoire` : schéma de mesure du banc ; remplaçant : le schéma définitif décidé par JF après les mesures). Il ne préjuge ni de l'organisation, ni de la forme, ni de l'interdiction de modifier un fait (questions Q-A à Q-C de la décision).

## 4. Mesures

| Id | Mesure | Unité |
| --- | --- | --- |
| M12a | faits écrits par seconde : total des faits divisé par la durée de l'écriture, de la première instruction au dernier engagement, tous fils confondus | faits/s |
| M12b | durée d'écriture d'un tick : de l'instruction qui ouvre le tick à son engagement ; médiane et maximum des ticks d'une exécution | ms |
| M12c | taille sur disque après l'écriture : table (avec ses données hors ligne) et index, mesurés séparément, rapportés à un million de faits | octets |
| M12d | aller-retour : pour chaque fait, les octets relus égalent les octets écrits et leur SHA-256 égale `Fact::hash` | réussite / échec |

M12c est ramenée au million par proportion linéaire à partir du nombre réel de faits écrits ; le rapport donne ce nombre, pour que la lecture ne confonde pas mesure et extrapolation. Les durées sont lues sur l'horloge système, dans le banc seulement.

## 5. Aller-retour obligatoire

Après chaque exécution, **hors des durées mesurées**, le banc relit tous les faits dans l'ordre (`region`, `tick`, `sequence`), recalcule leur SHA-256 et le compare à celui des octets écrits. Un seul écart rend la combinaison **échouée** : elle est signalée avec son premier fait différent, ses durées sont exclues des mesures (comme BG-I4) et le rapport l'affiche en tête. Cette lecture est une vérification, pas une lecture de jeu (§1).

## 6. Invariants

- **BS-I1** Les octets relus sont identiques aux octets écrits, pour chaque forme mesurée ; un écart est un échec, jamais un arrondi.
- **BS-I2** Le rapport ne contient aucune conclusion ni recommandation, y compris sur le schéma ; il décrit la machine (processeur, cœurs, mémoire, support du disque quand il est lisible), l'image (étiquette déclarée, empreinte, `server_version` lue sur la base) et le commit (`version.modified`, `version.reproducible`, BG-I6). Réglages du serveur relevés : `fsync`, `synchronous_commit`, `wal_sync_method`, `full_page_writes`, `max_wal_size`, `shared_buffers`.
- **BS-I3** Le schéma de mesure, le crate, le profil et cette spécification portent la marque `PROVISIONAL(g1-storage)` dans leurs 5 premières lignes ; ni le noyau, ni le serveur, ni le monde, ni les schémas, ni `regles/` n'y font référence. Le noyau ne dépend pas du crate (SD-I10 s'applique de même).
- **BS-I4** M12 n'entre pas dans `tools/verifier.sh` ; aucun test automatique ne se connecte à une base ; un test qui en a besoin est `#[ignore]` et ne tourne que par la commande explicite du §8.
- **BS-I5** Aucun mot de passe, aucun fichier `.env` ni aucune URL de connexion complète dans le dépôt, le rapport ou le journal d'exécution ; le mot de passe vient de l'environnement.
- **BS-I6** Le banc refuse de se connecter à une autre adresse que la boucle locale et à une autre base que `g1_bench`, car il supprime et recrée son schéma `g1_storage` avant chaque combinaison.
- **BS-I7** Les faits écrits sont ceux que le banc a produits, octet pour octet, dans l'ordre de chaque région ; même profil, mêmes octets (M9).
- **BS-I8** Le nombre de transactions de chaque mode d'écriture est celui qu'il annonce : égal au nombre de faits pour « un fait par transaction », au nombre de ticks écrits pour les deux autres.

## 7. Critères d'acceptation

Chaque `BS-T` est un test ou un contrôle de dépôt. Les scénarios portent sur la règle `@wip` « M12 » de `crates/g1_bench/tests/features/banc_g1.feature`.

| Id | Exigence | Énoncé | Type |
| --- | --- | --- | --- |
| BS-T01 | BS-I3 | Un contrôle de dépôt échoue si un fichier du crate, du schéma, du profil ou de cette spécification n'a pas la marque `PROVISIONAL(g1-storage)` dans ses 5 premières lignes. | propriété |
| BS-T02 | BS-I3 | Le même contrôle échoue si le noyau, le monde jouet, un schéma, `regles/` ou le serveur contient une référence à `g1-storage` ou `g1_storage`. | négatif |
| BS-T03 | BS-I4 | `tools/verifier.sh` ne lance ni le crate de mesure, ni Docker, ni `psql` ; aucun test non ignoré du crate ne lit `G1_PG_URL`. | propriété |
| BS-T04 | BS-I5 | Le dépôt ne contient aucun `.env` ni aucune chaîne `postgres://` suivie d'un identifiant et d'un mot de passe ; le rapport n'en contient pas non plus. | négatif |
| BS-T05 | BS-I6 | Une URL vers une adresse hors boucle locale est refusée avec son motif, aucune mesure. | négatif |
| BS-T06 | BS-I6 | Une URL vers une base autre que `g1_bench` est refusée avec son motif, aucune mesure. | négatif |
| BS-T07 | BS-I1, M12d | Pour chaque forme, 1 000 faits écrits puis relus donnent les mêmes octets et la même empreinte. | propriété |
| BS-T08 | BS-I1 | Une relecture dont un octet diffère est signalée comme échec, nomme le premier fait différent, et exclut les durées de la combinaison. | négatif |
| BS-T09 | M12 | La grille compte 72 combinaisons ; chacune porte médiane, minimum et maximum sur au moins 5 répétitions. | propriété |
| BS-T10 | M12a à M12c | Le rapport donne, par combinaison, les faits par seconde, la durée d'un tick (médiane et maximum), la taille de la table et celle de l'index par million de faits, avec le nombre réel de faits. | propriété |
| BS-T11 | BS-I8 | Le nombre de transactions engagées (relevé sur la base) vaut le nombre de faits pour « un fait par transaction » et le nombre de ticks pour « un tick par transaction » et pour `COPY`. | propriété |
| BS-T12 | BS-I2 | Le rapport donne machine, étiquette et empreinte d'image, `server_version`, réglages du serveur et commit ; il ne contient aucun champ de conclusion ou de recommandation. | propriété |
| BS-T13 | BS-I2 | Base injoignable : refus avec motif, aucune mesure, aucun rapport partiel. | négatif |
| BS-T14 | BS-I7 | Deux exécutions du même profil écrivent les mêmes octets (même empreinte de chaque région). | propriété |

Les tests BS-T05, BS-T06, BS-T08, BS-T09, BS-T12 et BS-T13 n'ont pas besoin de base (validation des paramètres, comparaison d'octets en mémoire, forme du rapport). BS-T07, BS-T10, BS-T11 et BS-T14 en ont besoin : `#[ignore]`, lancés par la commande du §8.

## 8. Mise en œuvre proposée

**Crate** : `crates/g1_storage`, distinct de `crates/g1_bench` (Q1), membre de l'espace de travail pour être formaté et analysé par les lints à chaque vérification ; il réutilise la génération et le rapport du banc par l'interface publique de `g1_bench`. Si cette interface ne donne pas les octets canoniques par région, le plan de code le dit **avant** tout code, et toute modification du banc suit BG-I1 (commit séparé) et l'accord de JF, `banc-g1.md` étant validée.

**Bibliothèque PostgreSQL** (Q2) : `postgres` (client synchrone de la famille rust-postgres), car le banc parallélise par fils (M2, M11) et n'a pas d'exécuteur asynchrone ; il offre transactions et `COPY`. Alternatives écartées : `tokio-postgres` (impose l'exécuteur asynchrone), `sqlx` (couche en plus pour une mesure). Version : **à vérifier** sur crates.io au plan de code, puis fixée exactement (`=x.y.z`) ; je n'écris aucun numéro que je n'ai pas relevé.

**Image Docker** (Q3) : l'image officielle `postgres` de Docker Hub, à étiquette complète et non flottante ; version proposée **`17.5`, à vérifier** (la commande `docker pull` échoue si l'étiquette n'existe pas). L'empreinte de l'image tirée est relevée et passée au banc, qui la consigne. Si l'image choisie est de version 18 ou plus, le point de montage du volume de données change : **à vérifier** avant de lancer.

**Commandes pour JF** (copier-coller ; la base est jetable, son volume est sur le disque de la machine pour que la durabilité soit mesurée, pas sur la mémoire) :

Lancer :

```bash
export G1_PG_IMAGE="postgres:17.5"
export G1_PG_PASSWORD="$(openssl rand -hex 16)"
docker pull "$G1_PG_IMAGE"
export G1_PG_IMAGE_DIGEST="$(docker image inspect --format '{{index .RepoDigests 0}}' "$G1_PG_IMAGE")"
docker run -d --name g1-storage-pg -e POSTGRES_PASSWORD="$G1_PG_PASSWORD" -e POSTGRES_DB=g1_bench -p 127.0.0.1:55432:5432 -v g1-storage-data:/var/lib/postgresql/data "$G1_PG_IMAGE"
until docker exec g1-storage-pg pg_isready -h 127.0.0.1 -U postgres -d g1_bench -q; do sleep 1; done
export G1_PG_URL="postgres://postgres:${G1_PG_PASSWORD}@127.0.0.1:55432/g1_bench"
```

Arrêter et tout effacer :

```bash
docker stop g1-storage-pg
docker rm g1-storage-pg
docker volume rm g1-storage-data
unset G1_PG_IMAGE G1_PG_IMAGE_DIGEST G1_PG_PASSWORD G1_PG_URL
```

Le port est lié à la boucle locale seulement. Le mot de passe est visible de la machine via `docker inspect` : acceptable pour une base jetable locale, jamais pour autre chose.

**Lancement du banc** (forme proposée, fixée au plan de code ; jamais par `verifier.sh`) : `cargo run --release -p g1_storage -- --profile tests/g1-storage/stockage-p1.json`.

## 9. Questions fermées pour JF

- **Q1** Crate distinct `crates/g1_storage` membre de l'espace de travail (compilé et analysé à chaque vérification, aucun test ne touche la base), plutôt qu'une fonctionnalité Cargo de `g1_bench` ? Oui / non.
- **Q2** Bibliothèque `postgres` synchrone, version relevée et fixée au plan de code ? Oui / autre.
- **Q3** Image officielle `postgres` en étiquette complète fixée, proposition `17.5` à vérifier ? Oui / autre version.
- **Q4** Même nombre de faits écrits dans les 72 combinaisons, la valeur étant fixée après un essai court puis validée par vous dans le profil, plutôt qu'un plafond de durée par combinaison ? Oui / non.
- **Q5** Ajouter, hors grille, un témoin `jsonb` (une mesure unique qui montre que les octets relus diffèrent) pour **constater** le fait établi (§3) au lieu de le supposer ? Oui / non.

## 10. Non-objectifs

Choisir le schéma définitif ; mesurer `jsonb` dans la grille ; mesurer la lecture pendant le jeu (la base n'est pas lue) ; mesurer un index BRIN [@postgresqlbrin] ou un autre index que la clé primaire ; réplication, réseau, plusieurs serveurs ; écrire du code de serveur ; mesurer le WAL pour lui-même [@postgresqlwal] ; modifier le noyau, le monde jouet ou `banc-g1.md`.

## 11. Enchaînement

1. Validation de cette spécification et de la règle `@wip` par JF (réponses Q1 à Q5).
2. Plan de code (interface de `g1_bench`, profil, forme du rapport, format de `COPY`), validé par JF.
3. Contrôle de dépôt BS-T01 à BS-T04, puis crate et tests, puis premier rapport sur la base du §8.
4. Le rapport est remis à JF ; il décide du schéma (Q-A à Q-C de la décision) ; la décision passe « acceptée » ou non par lui seul.
