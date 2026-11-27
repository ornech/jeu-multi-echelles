# Composant du noyau : banc G1, mesure M13 « validation durable et compression »
<!-- PROVISIONAL(g1-storage): mesure réservée au banc, sans conséquence sur le schéma tant que JF n'a pas décidé ; sortie : décision acceptée sur le schéma et le regroupement d'écriture du FactLog durable -->

- Statut : **validée par JF le 2026-11-25** (deux corrections appliquées : M13b à trois rythmes de production ; commande `rm` retirée du §4). **Reportée** : M13 n'est pas un critère de G1 ; déclencheur : le code du FactLog durable (persistance, après G1). Aucun `.feature` ni plan de code maintenant.
- Date : 2026-11-25
- Porte visée : G1
- Prolonge `specs/noyau/banc-g1-stockage.md` (M12, validée, **non modifiée**) et sa décision `docs/decisions/2026-11-24-support-du-journal-postgresql.md` (§7). Aucune décision acceptée n'est modifiée.
- **Aucun code n'est écrit** tant que cette spécification, ses scénarios `@wip` et le plan de code ne sont pas validés (CLAUDE.md).
- Identifiants propres : `BM-I` (invariants), `BM-T` (tests), `Q` (questions fermées, §8).

## 1. Objet

M12 a mesuré le débit d'écriture de lots dans PostgreSQL. Elle laisse trois questions que le choix du schéma et du regroupement d'écriture demande de mesurer, **sans conclure** (BM-I1) :

- **M13a** : une transaction par fait, en validation synchrone, avec `commit_delay` réglé selon la méthode de la documentation PostgreSQL [@postgresqlwalconfig] ;
- **M13b** : le délai entre la production d'un fait et sa validation durable, pour « un fait = une validation » et pour des petits lots de temps ;
- **M13c** : la compression par bloc (tick et région) avec les vrais octets des faits.

Les hypothèses de travail (validation synchrone, table partitionnée par région, forme `bytea`) sont celles du §7.3 de la décision ; elles **ne sont pas décidées** par JF. La mesure ne les tranche pas.

## 2. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | profil | fichier de données sous `tests/g1-storage/` (nouveau fichier `stockage-m13.json`), même format que `stockage-p1.json` ; **aucune valeur codée en dur** dans le banc |
| entrée | connexion | celle de M12 (`~/.config/sillage/g1-storage.json`) |
| entrée | valeur de `commit_delay` | **mesurée avant** par `pg_test_fsync` (§4), reportée par JF dans le profil |
| sortie | rapport | un JSON canonique par exécution et un résumé Markdown dans `docs/`, au format du rapport M12 |

Les faits sont les octets canoniques réels (`Fact::canonical_bytes`) produits par le banc avec le monde jouet, comme en M12. Comme en M12, le profil déclare la durée du tick du banc ; le rapport rappelle que le tick de région du jeu vaut 60 000 ms du monde et le tick de bulle 1 000 ms (`specs/noyau/temps-logique-et-ticks.md`).

## 3. Mesures

**M13a, une transaction par fait, validation synchrone.**
- `synchronous_commit = on`, `commit_siblings` à sa valeur par défaut ;
- `commit_delay` réglé à **la moitié du temps moyen d'écriture forcée d'un bloc de 8 Ko**, mesuré par `pg_test_fsync` (§4) ; témoin avec `commit_delay = 0` ;
- 1, 4, 16 et 32 connexions ;
- relevé : faits par seconde, délai de validation par fait (médiane, 99e centile).

**M13b, délai production → validation durable.**
- Pour deux regroupements : (i) « un fait = une validation » (group commit de M13a) ; (ii) lots de temps de **10, 25 et 50 ms** (les faits produits pendant la fenêtre sont écrits ensemble en une transaction) ;
- le délai court de l'instant de production du fait (horloge monotone du banc) à la fin de la validation durable ;
- relevé : médiane et 99e centile du délai, par regroupement, pour 1, 4 et 16 régions productrices ;
- **trois rythmes de production fixés**, d'environ 700, 7 000 et 70 000 faits par seconde, déclarés comme données du profil (aucune valeur codée en dur).

**M13c, compression par bloc.**
- Blocs : un bloc par (tick, région), avec les vrais octets des faits ;
- algorithme : zstd, niveau par défaut de la bibliothèque, puis un niveau plus bas et un plus haut déclarés dans le profil ;
- relevé : octets avant et après, rapport de taille, temps de compression et de décompression par bloc (médiane, maximum), pour les durées de tick du profil ;
- les faits ne contiennent pas encore d'arbre (décision `2026-11-25-granularite-et-forme-des-faits.md`) : M13c mesure les faits à plat ; l'estimation « en arbre » de la décision reste illustrative.

**M13d, coût de l'autovacuum.** M12 ne l'a pas mesuré : son témoin (144 667 faits/s) est comparé à une référence dont la dispersion dépasse 20 % ; le coût de l'autovacuum n'est pas mesurable avec ce témoin.
- une combinaison **stable**, choisie dans le rapport M12 parmi celles dont la dispersion est inférieure à 5 % (seuil du profil, DÉCISION DE CONCEPTION à valider) ;
- mêmes faits, mêmes répétitions, avec autovacuum actif puis désactivé sur les tables du banc uniquement ;
- relevé : faits par seconde et dispersion dans chaque cas ; la différence n'est donnée que si les intervalles de dispersion ne se recouvrent pas, sinon le rapport écrit « non mesurable ».

## 4. Commande `pg_test_fsync` à copier (pour JF)

Elle mesure le temps d'écriture forcée sur le **même système de fichiers que les données** (ext4, disque système `nvme0n1p2`). Elle écrit un fichier d'essai de quelques Mo, que `pg_test_fsync` supprime lui-même ; l'exécution dure environ une minute avec 5 secondes par essai.

```bash
sudo -u postgres /usr/lib/postgresql/19/bin/pg_test_fsync -f /var/lib/postgresql/pg_test_fsync.out -s 5
```

Lire la ligne de la méthode que le serveur utilise (`wal_sync_method`, relevée par le banc : `fdatasync`), dans la section « Compare file sync methods using one 8kB write » : le temps par opération est donné en microsecondes. **`commit_delay` = la moitié de cette valeur, en microsecondes** [@postgresqlwalconfig]. JF reporte la valeur dans `tests/g1-storage/stockage-m13.json` (statut : DÉCISION DE CONCEPTION, valeur mesurée, machine et date en note). La mesure s'applique avec `ALTER SYSTEM` puis rechargement, ou par `SET` de session si le réglage le permet ; le banc relève la valeur effectivement active.

### 4 bis. Relevé de JF du 2026-11-25 et droit de régler `commit_delay`

Relevé `pg_test_fsync` (PostgreSQL 19, SSD NVMe SAMSUNG MZVL2512HCJQ-00BH1), une écriture de 8 Ko :

| Méthode | Opérations par seconde | µs par opération |
|---|---|---|
| `fdatasync` (la plus rapide, celle du serveur) | 363,9 | 2 748 |
| `open_datasync` | | 5 153 |
| `fsync` | | 8 309 |

- **Concordance avec M12** : 364 faits/s pour une transaction par fait, validation synchrone, 1 fil. Le débit à 1 fil est donc borné par une écriture forcée par fait.
- **`commit_delay` de M13a = 1 374 µs** (moitié de 2 748) ; `wal_sync_method = fdatasync` inchangé. Valeur à déclarer dans `stockage-m13.json` (fichier non encore créé).
- **Droit de régler le paramètre** : `commit_delay` est réservé aux superutilisateurs et aux rôles ayant le privilège SET sur ce paramètre [@postgresqlwalconfig]. `g1_bench` ne devient pas superutilisateur. Commande à exécuter en tant que `postgres` (syntaxe `GRANT { SET | ALTER SYSTEM } ON PARAMETER paramètre TO rôle`, vérifiée dans la page GRANT de la documentation de PostgreSQL 19) :

```bash
sudo -u postgres psql -p 5432 -d g1_bench -c "GRANT SET ON PARAMETER commit_delay TO g1_bench;"
```

Le banc fixe `commit_delay` par session (`SET commit_delay = 1374`) et relève la valeur effective dans le rapport. Pour retirer le droit : `REVOKE SET ON PARAMETER commit_delay FROM g1_bench;`.

## 5. Discipline (identique à M12)

- **BM-I1** : le banc rapporte, **aucun verdict** ; JF décide.
- **BM-I2** : 3 répétitions par combinaison ; médiane, minimum, maximum ; dispersion supérieure à 20 % signalée dans l'en-tête du rapport.
- **BM-I3** : machine et paramètres du serveur relevés (processeur, mémoire, système, version, `fsync`, `synchronous_commit`, `commit_delay`, `commit_siblings`, `wal_sync_method`, `max_wal_size`, `checkpoint_timeout`, `shared_buffers`), commit et état de l'arbre.
- **BM-I4** : base jetable ; chaque essai travaille dans un schéma à lui, supprimé s'il réussit, gardé s'il échoue (comme les tests de M12).
- **BM-I5** : hors de `tools/verifier.sh`. Le banc se lance à la main ; seuls ses tests de garde (schémas, quota, relevés) relèvent de la suite.
- **BM-I6** : le nombre de faits écrits est le nombre **réellement** écrit (`facts_written`), jamais la cible : en M12, 41 250 faits ont été écrits pour une cible de 50 000.
- **BM-I7** : aller-retour des octets vérifié (mêmes octets, même empreinte) pour M13a et M13b ; pour M13c, la décompression restitue les octets canoniques.

## 6. Critères d'acceptation (en langage naturel ; le `.feature` `@wip` viendra après validation)

1. Le profil `stockage-m13.json` déclare tous les paramètres ; sans lui, le banc refuse de démarrer.
2. Pour M13a, le rapport donne, pour 1, 4, 16 et 32 connexions : débit, médiane et 99e centile du délai, avec et sans `commit_delay`.
3. Pour M13b, le rapport donne, pour chaque regroupement et chaque nombre de régions, la médiane et le 99e centile du délai.
4. Pour M13c, le rapport donne taille avant/après et temps pour chaque niveau.
5. Les trois mesures relèvent les valeurs effectives des paramètres du serveur.
6. Aucun verdict, aucune recommandation, aucun mot « meilleur » dans le rapport.
7. Un test échoué laisse son schéma ; un test réussi le supprime.
8. Pour M13d, le rapport donne, sur une combinaison stable, le débit avec et sans autovacuum et la dispersion de chaque cas, ou « non mesurable ».

## 7. Mise en œuvre proposée (non commencée)

Extension du crate `g1_storage` (banc et rapport) ; la compression zstd demande une dépendance nouvelle, à valider par JF avant tout code (Q-M13-2). Ordre : profil et relevés, M13a, M13b, M13c, rapport.

## 8. Questions fermées pour JF

- **Q-M13-1** : valides-tu le plan des trois mesures et leurs paramètres (§3) ? oui / non
- **Q-M13-2** : acceptes-tu l'ajout d'une dépendance zstd pour M13c ? **oui** (JF, 2026-11-25), dans `g1_storage` seulement
- **Q-M13-3** : les lots de temps de 10, 25 et 50 ms suffisent-ils, ou en ajoutes-tu ? **suffisent** (JF, 2026-11-25)
- **Q-M13-4** : lances-tu `pg_test_fsync` (§4) et reportes-tu la valeur dans le profil ? **fait** (§4 bis)

## 9. Non-objectifs

Pas de choix de schéma, de regroupement ni de validation synchrone ou non ; pas de mesure de l'arbre de Merkle ; pas de réplication ; pas de lecture pendant le jeu ; pas de modification de M12.
