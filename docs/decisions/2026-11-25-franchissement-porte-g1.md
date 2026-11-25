# Décision : franchissement de la porte G1

- **Date** : 2026-11-25
- **Statut** : acceptée (JF, 2026-11-25)
- **Origine** : décisions de JF du 2026-11-25 (révision unique des cibles ; M13 reportée)
- **Modifie** : `docs/feuille-de-route.md`, phase 1, critères de la porte G1 (mise à jour de la section 5, appliquée)
- **Rapports** : rapport du banc G1 daté du 2026-11-23 et rapport du banc de stockage M12 daté du 2026-11-24, tous deux dans `docs/` (fichiers `docs/rapport-banc-g1-*.md`)

Cette décision consigne, pour chaque critère, la preuve identifiable et l'état. JF l'a acceptée le 2026-11-25 (réponses en section 7).

## 1. Révision unique des cibles (décidée le 2026-11-25)

La feuille de route prévoit une seule révision des cibles, à la fin du premier banc. La voici.

- **Retirée de G1** : « 10 ans du monde en une heure au plus ». Remplacée par la décision acceptée D3 (génération d'une préhistoire en un à deux jours). M10 donne le rapport entre le débit mesuré et le débit nécessaire.
- **Précisée** : « rejeu depuis un instantané d'un mois en une minute au plus » est jugé à 100 000 entités, **sur estimation** à partir des débits mesurés. Un mois représente environ 40 à 70 M de faits ; la vérification mesurée est d'environ 1,24 M faits/s sur un cœur (rapport du 2026-11-23, §4.2), soit environ 35 à 60 s ; plus rapide en parallèle par région (M11). La mesure réelle est reportée à la persistance : un mois de faits ne tient pas en mémoire dans le banc actuel.
- **Machine de référence** : le portable de JF (Intel Core i5-11400H, 6 cœurs, 12 fils logiques, 31 Go, Ubuntu 22.04.5, SSD NVMe SAMSUNG MZVL2512HCJQ-00BH1).
- **Inchangées** : toutes les autres cibles.

## 2. Critères de G1

| # | Critère (après révision) | Preuve | État |
| --- | --- | --- | --- |
| 1 | Même graine, même FactLog | Test du noyau `same_seed_gives_the_same_journal_and_checkpoints` (`crates/kernel/src/snapshot.rs`) ; BG-T04 / M9 : journaux identiques octet par octet en séquentiel et en parallèle (spécification `specs/noyau/banc-g1.md`) ; rapport du 2026-11-23, §1 : « journaux identiques en séquentiel et en parallèle » aux trois paliers ; `reproducible: true` (commit `ba1b47e`, arbre propre) ; empreintes de référence figées, GD-T06 (négatif GD-T07), dans `crates/toy-world/tests/duration.rs` | atteint |
| 2 | Le rejeu depuis un instantané donne le même état que le rejeu complet | Tests `replay_from_a_snapshot_equals_full_replay` (`crates/kernel/src/snapshot.rs`) et `replay_and_snapshot_replay_agree_for_any_payload_type` (`crates/kernel/tests/generic_payload.rs`) ; GD-T03 (un an, 20 graines) et GD-T04 (10 ans, 20 graines) ; BG-T06 / M4 ; rapport du 2026-11-23, §1 : empreinte d'état du rejeu complet et du chargement ancré égales à celle de la génération | atteint |
| 3 | Conservation sur 10 ans du monde et 20 graines (bloquante), avec une version d'un an en intégration continue | GD-T02 (10 ans, 20 graines, 3 régions) lancé en release par `tools/verifier.sh` (73 s mesurées, spécification `specs/noyau/garanties-de-duree-g1.md`) ; GD-T01 (un an, 20 graines, à chaque commit) ; GD-T05 (anomalie injectée détectée) ; flux `.github/workflows/rust.yml`, exécution GitHub 45339825151, révision `b75d716` : vert en debug et en release, empreintes de référence retrouvées (GD-I3, GD-I4) ; commit des tests : `b75d716` | atteint. Réserve : la seule exécution de l'intégration continue consignée date de `b75d716` ; aucune n'est consignée sur le commit qui portera l'acceptation (question Q1) |
| 4 | 100 000 entités | Palier P2 du banc (`tests/g1-bench/p2-cible.json`), rapport du 2026-11-23 : 1 389 138 faits générés, génération séquentielle 7,46 s, pic de résidence 2,23 Go ; P3 (1 000 000 d'entités) aussi mesuré, 16,9 Go sur 31 | atteint |
| 5 | Rejeu complet au moins aussi rapide que la génération | Rapport du 2026-11-23, §3 : rapport mesuré 5,87 (P1), 5,87 (P2), 5,78 (P3) ; BG-T05 / M3 | atteint (5,8 fois) |
| 6 | Rejeu depuis un instantané d'un mois en une minute au plus, à 100 000 entités | Aucune mesure : le rapport du 2026-11-23 (§3) l'indique « non mesurable ici ». Estimation de la section 1 à partir de M4 (chargement ancré), M10 et M11 : 35 à 60 s sur un cœur, moins en parallèle par région (accélération mesurée ×6,1 à 12 fils à P2 et P3) | atteint sur estimation ; mesure réelle reportée à la persistance |
| 7 | Coût du stockage durable mesuré (M12) | Rapport du banc de stockage du 2026-11-24 (`docs/rapport-banc-g1-stockage-*.md` et son `.json`) (PostgreSQL 19.0 natif, commit `1f7eaba`, arbre propre, 41 250 faits écrits, 3 répétitions) ; spécification `specs/noyau/banc-g1-stockage.md`. Le rapport ne conclut pas ; la conclusion revient à JF. 12 combinaisons sur 72 dépassent 20 % de dispersion | atteint (mesuré). Le schéma durable n'est pas décidé ; il ne l'est pas par cette décision |

**Abandonné** : « 10 ans du monde en une heure au plus » (section 1), remplacé par D3. Il n'est pas compté.

**Non requis par G1, déjà décidé** : l'évolution de format (convertisseur v1 vers v2) est reportée à G2 ; ARM reporté.

## 3. M13 : reportée, non critère de G1

La spécification `specs/noyau/banc-g1-stockage-m13.md` est validée par JF le 2026-11-25, avec deux corrections appliquées : M13b à trois rythmes de production fixés (environ 700, 7 000 et 70 000 faits/s, données du profil) ; `pg_test_fsync` supprime lui-même son fichier d'essai (commande `rm` retirée du §4). Q-M13-2 oui (zstd dans `g1_storage` seulement), Q-M13-3 : 10, 25 et 50 ms suffisent, Q-M13-4 fait.

M13 n'est **pas** un critère de G1. **Déclencheur** : le code du FactLog durable (persistance, après G1). Ni `.feature` ni plan de code maintenant. Les décisions `2026-11-24-support-du-journal-postgresql.md` et `2026-11-25-granularite-et-forme-des-faits.md` restent « proposées » jusqu'aux résultats de M13.

## 4. Ce qui reste ouvert en phase 1 et n'est pas un critère de G1

| Point | Destination proposée | Question fermée |
| --- | --- | --- |
| Seuils des tests du hasard (Q3 : HC-T03, T05, T06, T10 ; 4 graines, 10⁶ clés, 5 et 6 déviations standard, fixés par Claude le 2026-11-23) | Confirmation par JF maintenant : ce sont des paramètres de test, sans effet sur les règles | **Q2.** Confirmes-tu ces seuils ? oui / non |
| HC-T15 (batterie TestU01, outil externe non choisi) | Reporté à la phase 2 (porte G2) : l'outil se choisit avec la première règle qui tire au hasard | **Q3.** Reportes-tu HC-T15 à la phase 2 ? oui / non |
| Outillage du dépôt (étape 14, `outillage-du-depot.md`, « à valider par JF ») | Reporté à la phase 2, au premier besoin du code qui l'exige | **Q4.** Reportes-tu l'étape 14 à la phase 2 ? oui / non |
| Restes de l'étape 8 : régimes temporels (TL-T04, T12 faits), lookahead (TL-T07, T08), TL-T03a/b, attribution des bulles (Q10, à valider par JF) | Lookahead et bulles : phase 4 (porte G4, « lookahead » est un livrable de la phase 4). TL-T03a/b suivent l'attribution de l'identifiant de bulle : phase 4 | **Q5.** Reportes-tu TL-T07, T08, TL-T03a/b et Q10 à la phase 4 ? oui / non |
| Prototype papier (étape 16, proposé ; décisions associées déjà acceptées le 2026-11-25) | Poursuit en parallèle, hors porte ; JF le valide quand il le décide | Aucune question : pas un critère de G1 |
| Travaux gelés et dégel du squelette | Dégel selon la liste de la section 5 | **Q6.** Dégèles-tu les travaux gelés à l'acceptation de cette décision ? oui / non |
| Points ouverts de l'étape 13 (lien `ReasonId` et registre, `components` non lus, purge des composants externes) | Phase 2, au premier code qui les exige | **Q7.** Reportes-tu ces trois points à la phase 2 ? oui / non |
| Persistance, origine du temps du monde, déclencheur de M13, mesure réelle du mois de rejeu | Sujet « Persistance » de la feuille de route (déjà planifié) | Aucune question |

## 5. Mise à jour de la feuille de route (appliquée le 2026-11-25 après l'acceptation)

Appliquée dans `docs/feuille-de-route.md` avec les réponses de la section 7 :

1. **En-tête** : ajouter la ligne « Mise à jour : 2026-11-25, porte G1 franchie (`docs/decisions/2026-11-25-franchissement-porte-g1.md`). »
2. **Phase en cours** : phase 2 (première règle sourcée) ; étape 15 terminée.
3. **Phase 1, porte G1** : remplacer la liste par les critères du tableau de la section 2 avec l'état ; supprimer « 10 ans du monde en une heure au plus » (remplacé par D3) ; indiquer « porte franchie le 2026-11-25 ».
4. **Tableau, étape 15** : « terminée ; porte G1 franchie le 2026-11-25 ». **Étape 16** : état inchangé, hors porte.
5. **Gel** : lever le gel pour les graines, la préhistoire, les statuts d'organisations, une seconde organisation, l'extension du client et les nouvelles règles de jeu, **dans la limite de la phase 2** ; la dérogation du 2026-11-25 (`2026-11-25-statuts-propriete-consequences.md`) devient sans objet.
6. **Travaux du dégel du squelette** : ajouter à l'existant (nommage des affirmations) les graines et leur conflit de terme avec le glossaire, `specs/graines/graines.feature` non branché au harnais, la préhistoire et les organisations.
7. **Phase 2, livrables** : supprimer la parenthèse sur le coût du stockage (mesuré par M12) ; ajouter « M13 : déclencheur le code du FactLog durable ».
8. **Reports consignés** : section 4 de cette décision, selon les réponses de JF.

## 6. Questions fermées pour JF

- **Q1.** Faut-il constater une exécution verte de l'intégration continue sur le commit de cette décision avant l'acceptation ? oui / non (le commit n'est pas poussé par Claude)
- **Q2 à Q7** : voir le tableau de la section 4.
- **Q8.** Acceptes-tu le franchissement de G1, avec les états du tableau de la section 2 (dont les critères 6 « sur estimation » et 3 sous réserve) ? oui / non

## 7. Réponses de JF (2026-11-25)

- **Q1.** Non bloquant : JF pousse lui-même ; la CI sur le commit `5e733a0` se constate ensuite. Réserve du critère 3 maintenue jusque-là.
- **Q2.** Oui : seuils de Q3 (HC-T03, T05, T06, T10) confirmés.
- **Q3.** Oui : HC-T15 reporté à la phase 2, à traiter tôt, avant la première règle qui tire au hasard.
- **Q4.** Non : l'outillage du dépôt (étape 14) est traité maintenant, hors critère de G1 ; questions Q6, Q7 et Q15 de `specs/noyau/outillage-du-depot.md` à poser à JF.
- **Q5.** Oui : TL-T07, T08, TL-T03a/b et Q10 reportés à la phase 4.
- **Q6.** Dégel **par étapes**, non en bloc : l'ordre et le déclencheur de chaque étape restent à fixer ; jusque-là le gel s'applique à ce qui n'est pas dégelé.
- **Q7.** JF ne sait pas ; tranché par Claude (signalé au compte rendu) : les trois points sont reportés à la phase 2, au premier code qui les exige, sans scénario. Ce sont des manques, non du code actif ; commenter du code est interdit par `CLAUDE.md`.
- **Q8.** Oui : franchissement de G1 accepté, avec les états de la section 2.
