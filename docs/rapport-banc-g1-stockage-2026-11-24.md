# Banc de stockage G1 (M12) : rapport de mesure du 2026-11-24

<!-- PROVISIONAL(g1-storage): les mesures portent sur le monde jouet ; sortie : décision acceptée sur le schéma durable du FactLog (specs/noyau/banc-g1-stockage.md) -->

- Spécification : `specs/noyau/banc-g1-stockage.md` et `specs/noyau/banc-g1-stockage-complements.md` (BS-I5 : le banc rapporte, JF décide ; **ce document ne conclut pas**).
- Données brutes : `docs/rapport-banc-g1-stockage-2026-11-24.json` (copie de `target/g1-storage-report.json`). Le corps du rapport ci-dessous est la copie de `target/g1-storage-report.md`, sans modification.
- Mesure lancée par JF le 2026-11-24 sur PostgreSQL 19.0 natif, commit `1f7eaba`, arbre propre.

## À lire avant les chiffres

1. **Nombre de faits écrits : 41 250, et non 50 000.** La cible `facts_target` vaut 50 000, mais le quota par région est coupé en fin de tick : le profil s'arrête au dernier tick complet qui ne dépasse pas la cible. Toutes les combinaisons écrivent les mêmes 41 250 faits (champ `facts_written`). Les débits (faits/s) et les tailles par million de faits sont calculés sur ce nombre.
2. **Dispersion : 12 combinaisons sur 72 dépassent 20 % entre répétitions** (champ `dispersion` du JSON). Dix sont en `synchronous_commit = off`, deux en `on`. Pour ces combinaisons, la médiane de trois répétitions se lit avec prudence ; la validation asynchrone est la plus touchée.

   | n° | forme | organisation | écriture | synchronous_commit | régions |
   |---|---|---|---|---|---|
   | 1 | bytea | single_table | transaction_per_fact | off | 4 |
   | 2 | bytea | single_table | multi_row_insert_per_tick | on | 16 |
   | 3 | bytea | single_table | multi_row_insert_per_tick | off | 4 |
   | 4 | bytea | single_table | multi_row_insert_per_tick | off | 16 |
   | 5 | bytea | single_table | copy_per_tick | on | 16 |
   | 6 | bytea | single_table | copy_per_tick | off | 1 |
   | 7 | bytea | partitioned_by_region | multi_row_insert_per_tick | off | 16 |
   | 8 | json | single_table | multi_row_insert_per_tick | off | 16 |
   | 9 | json | single_table | copy_per_tick | off | 4 |
   | 10 | json | single_table | copy_per_tick | off | 16 |
   | 11 | json | partitioned_by_region | copy_per_tick | off | 4 |
   | 12 | json | partitioned_by_region | copy_per_tick | off | 16 |

3. **Durée du tick du banc : une heure du monde (3 600 000 ms), monde jouet.** Le profil `stockage-p1` fixe `tick_duration_ms = 3 600 000`. Dans le jeu, le tick de région vaut 60 000 ms du monde (`data/monde-reference/parametres/temps.json`, `specs/noyau/temps-logique-et-ticks.md`) et le tick de bulle 1 000 ms. Le nombre de faits par tick du banc et la taille des lots écrits (donc les mesures par tick, M12b) ne se transposent pas tels quels au jeu.

---

# Banc de stockage G1 (M12) : rapport de mesure

## Machine et version

- processor : 11th Gen Intel(R) Core(TM) i5-11400H @ 2.70GHz
- logical_threads : 12
- memory : 32524900 kB
- system : Linux 6.8.0-149-generic
- commit : 1f7eabacfa0f2f89663e6109a5776680e8f50db8
- arbre modifié : false

## Base de données

- server_version : 19.0 (Ubuntu 19.0-2.pgdg22.04+1)
- checkpoint_timeout : 5min
- commit_delay : 0
- fsync : on
- full_page_writes : on
- max_wal_size : 1GB
- shared_buffers : 128MB
- synchronous_commit : on
- wal_buffers : 4MB
- wal_compression : off
- wal_level : replica
- wal_sync_method : fdatasync

## Stockage du répertoire de données

- disk_type : SSD NVMe (relevé)
- filesystem : ext4 (relevé)

- copy_format : binary
- facts_written : 41250

## Combinaisons

| forme | organisation | écriture | synchronous_commit | régions | état | M12a médiane (faits/s) | M12b médiane (ns) | M12c table (o/million) | M12c index (o/million) |
|---|---|---|---|---|---|---|---|---|---|
| bytea | single_table | transaction_per_fact | on | 1 | retenue | 364 | 135275702 | 432140412 | 40910351 |
| bytea | single_table | transaction_per_fact | on | 4 | retenue | 775 | 256148059 | 432140412 | 64741624 |
| bytea | single_table | transaction_per_fact | on | 16 | retenue | 3026 | 258603011 | 433133381 | 70103660 |
| bytea | single_table | transaction_per_fact | off | 1 | retenue | 11771 | 4108562 | 432140412 | 40910351 |
| bytea | single_table | transaction_per_fact | off | 4 | retenue | 32096 | 5896416 | 432140412 | 64940218 |
| bytea | single_table | transaction_per_fact | off | 16 | retenue | 19780 | 36516184 | 433133381 | 69905066 |
| bytea | single_table | multi_row_insert_per_tick | on | 1 | retenue | 17001 | 2951682 | 432140412 | 40910351 |
| bytea | single_table | multi_row_insert_per_tick | on | 4 | retenue | 39382 | 5082136 | 432339006 | 65138812 |
| bytea | single_table | multi_row_insert_per_tick | on | 16 | retenue | 87958 | 5640128 | 432736193 | 70302254 |
| bytea | single_table | multi_row_insert_per_tick | off | 1 | retenue | 164720 | 270747 | 432140412 | 40910351 |
| bytea | single_table | multi_row_insert_per_tick | off | 4 | retenue | 459541 | 371840 | 432339006 | 64145842 |
| bytea | single_table | multi_row_insert_per_tick | off | 16 | retenue | 237712 | 1686397 | 432736193 | 70302254 |
| bytea | single_table | copy_per_tick | on | 1 | retenue | 17822 | 2843446 | 432140412 | 40910351 |
| bytea | single_table | copy_per_tick | on | 4 | retenue | 38073 | 5215982 | 432339006 | 65337406 |
| bytea | single_table | copy_per_tick | on | 16 | retenue | 114818 | 5369874 | 440679951 | 70500848 |
| bytea | single_table | copy_per_tick | off | 1 | retenue | 229975 | 175480 | 432140412 | 40910351 |
| bytea | single_table | copy_per_tick | off | 4 | retenue | 400069 | 263661 | 432339006 | 64741624 |
| bytea | single_table | copy_per_tick | off | 16 | retenue | 232420 | 1636773 | 438694012 | 70302254 |
| bytea | partitioned_by_region | transaction_per_fact | on | 1 | retenue | 365 | 135383811 | 445644800 | 47662545 |
| bytea | partitioned_by_region | transaction_per_fact | on | 4 | retenue | 766 | 257007878 | 445644800 | 47662545 |
| bytea | partitioned_by_region | transaction_per_fact | on | 16 | retenue | 3055 | 255984969 | 445644800 | 47662545 |
| bytea | partitioned_by_region | transaction_per_fact | off | 1 | retenue | 11615 | 4159900 | 445644800 | 47662545 |
| bytea | partitioned_by_region | transaction_per_fact | off | 4 | retenue | 33249 | 5864394 | 445644800 | 47662545 |
| bytea | partitioned_by_region | transaction_per_fact | off | 16 | retenue | 52394 | 10384395 | 445644800 | 47662545 |
| bytea | partitioned_by_region | multi_row_insert_per_tick | on | 1 | retenue | 17666 | 2872310 | 445644800 | 47662545 |
| bytea | partitioned_by_region | multi_row_insert_per_tick | on | 4 | retenue | 40438 | 5086924 | 445644800 | 47662545 |
| bytea | partitioned_by_region | multi_row_insert_per_tick | on | 16 | retenue | 142713 | 5269223 | 445644800 | 47662545 |
| bytea | partitioned_by_region | multi_row_insert_per_tick | off | 1 | retenue | 162487 | 267865 | 445644800 | 47662545 |
| bytea | partitioned_by_region | multi_row_insert_per_tick | off | 4 | retenue | 511474 | 344333 | 445644800 | 47662545 |
| bytea | partitioned_by_region | multi_row_insert_per_tick | off | 16 | retenue | 430527 | 1294352 | 445644800 | 47662545 |
| bytea | partitioned_by_region | copy_per_tick | on | 1 | retenue | 17549 | 2858105 | 445644800 | 47662545 |
| bytea | partitioned_by_region | copy_per_tick | on | 4 | retenue | 39897 | 5163446 | 445644800 | 47662545 |
| bytea | partitioned_by_region | copy_per_tick | on | 16 | retenue | 146087 | 5296779 | 445644800 | 47662545 |
| bytea | partitioned_by_region | copy_per_tick | off | 1 | retenue | 263809 | 172778 | 445644800 | 47662545 |
| bytea | partitioned_by_region | copy_per_tick | off | 4 | retenue | 641273 | 255441 | 445644800 | 47662545 |
| bytea | partitioned_by_region | copy_per_tick | off | 16 | retenue | 380935 | 1641946 | 445644800 | 47662545 |
| json | single_table | transaction_per_fact | on | 1 | retenue | 361 | 135584792 | 432140412 | 40910351 |
| json | single_table | transaction_per_fact | on | 4 | retenue | 767 | 257759373 | 432140412 | 64741624 |
| json | single_table | transaction_per_fact | on | 16 | retenue | 3006 | 260782460 | 434722133 | 70103660 |
| json | single_table | transaction_per_fact | off | 1 | retenue | 11313 | 4382300 | 432140412 | 40910351 |
| json | single_table | transaction_per_fact | off | 4 | retenue | 30745 | 6305755 | 432537600 | 65138812 |
| json | single_table | transaction_per_fact | off | 16 | retenue | 51139 | 11606147 | 433530569 | 70103660 |
| json | single_table | multi_row_insert_per_tick | on | 1 | retenue | 15086 | 3054068 | 432140412 | 40910351 |
| json | single_table | multi_row_insert_per_tick | on | 4 | retenue | 40883 | 5009978 | 432339006 | 65138812 |
| json | single_table | multi_row_insert_per_tick | on | 16 | retenue | 146202 | 5373434 | 435913696 | 70302254 |
| json | single_table | multi_row_insert_per_tick | off | 1 | retenue | 115259 | 396839 | 432140412 | 40910351 |
| json | single_table | multi_row_insert_per_tick | off | 4 | retenue | 321950 | 512447 | 432339006 | 64940218 |
| json | single_table | multi_row_insert_per_tick | off | 16 | retenue | 346420 | 1658969 | 432140412 | 70302254 |
| json | single_table | copy_per_tick | on | 1 | retenue | 16035 | 2999463 | 432140412 | 40910351 |
| json | single_table | copy_per_tick | on | 4 | retenue | 39351 | 5283251 | 432140412 | 64543030 |
| json | single_table | copy_per_tick | on | 16 | retenue | 144259 | 5501426 | 442864484 | 69905066 |
| json | single_table | copy_per_tick | off | 1 | retenue | 242480 | 198358 | 432140412 | 40910351 |
| json | single_table | copy_per_tick | off | 4 | retenue | 383367 | 287966 | 432140412 | 64741624 |
| json | single_table | copy_per_tick | off | 16 | retenue | 498575 | 778894 | 432339006 | 70302254 |
| json | partitioned_by_region | transaction_per_fact | on | 1 | retenue | 362 | 136132302 | 445644800 | 47662545 |
| json | partitioned_by_region | transaction_per_fact | on | 4 | retenue | 768 | 256941183 | 445644800 | 47662545 |
| json | partitioned_by_region | transaction_per_fact | on | 16 | retenue | 3077 | 255061798 | 445644800 | 47662545 |
| json | partitioned_by_region | transaction_per_fact | off | 1 | retenue | 11128 | 4419142 | 445644800 | 47662545 |
| json | partitioned_by_region | transaction_per_fact | off | 4 | retenue | 30651 | 6240734 | 445644800 | 47662545 |
| json | partitioned_by_region | transaction_per_fact | off | 16 | retenue | 48726 | 11053190 | 445644800 | 47662545 |
| json | partitioned_by_region | multi_row_insert_per_tick | on | 1 | retenue | 16204 | 3137992 | 445644800 | 47662545 |
| json | partitioned_by_region | multi_row_insert_per_tick | on | 4 | retenue | 39033 | 5229035 | 445644800 | 47662545 |
| json | partitioned_by_region | multi_row_insert_per_tick | on | 16 | retenue | 138310 | 5309683 | 445644800 | 47662545 |
| json | partitioned_by_region | multi_row_insert_per_tick | off | 1 | retenue | 112536 | 401122 | 445644800 | 47662545 |
| json | partitioned_by_region | multi_row_insert_per_tick | off | 4 | retenue | 330069 | 485903 | 445644800 | 47662545 |
| json | partitioned_by_region | multi_row_insert_per_tick | off | 16 | retenue | 271849 | 2336655 | 445644800 | 47662545 |
| json | partitioned_by_region | copy_per_tick | on | 1 | retenue | 17639 | 2782245 | 445644800 | 47662545 |
| json | partitioned_by_region | copy_per_tick | on | 4 | retenue | 39105 | 5305073 | 445644800 | 47662545 |
| json | partitioned_by_region | copy_per_tick | on | 16 | retenue | 140528 | 5475202 | 445644800 | 47662545 |
| json | partitioned_by_region | copy_per_tick | off | 1 | retenue | 228100 | 202467 | 445644800 | 47662545 |
| json | partitioned_by_region | copy_per_tick | off | 4 | retenue | 364492 | 268935 | 445644800 | 47662545 |
| json | partitioned_by_region | copy_per_tick | off | 16 | retenue | 302375 | 1483284 | 445644800 | 47662545 |

## Témoin jsonb

- classement : écart attendu

## Témoin autovacuum actif

- coût réel sous-estimé : l'autovacuum est désactivé pendant la mesure
- état : retenue
- M12a médiane (faits/s) : 144667
- M12b médiane (ns) : 5301625
- M12c table (o/million) : 437502448
- M12c index (o/million) : 70302254
