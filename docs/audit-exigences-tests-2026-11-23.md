# Audit exigences / tests du 2026-11-23

Objet : vérifier que le code du noyau (`crates/kernel`) et du monde jouet (`crates/toy-world`) fait ce que les spécifications `specs/noyau/` prétendent, avant l'étape 15 (banc G1).
Statut : constat de Claude, à lire par JF. Aucune décision n'est prise ici ; aucun fichier de code ni de spécification validée n'a été modifié.

## 1. Méthode et limites

- Exécution de `cargo test --workspace` : aucun échec. Noyau : 90 tests unitaires et une centaine de tests d'intégration ; `toy-world` : 15 ; `world` : 37 ; `server` : 79 (dont 2 ignorés) ; `protocol` : 26 ; `client` : 26 (dont 1 ignoré).
- Recoupement des identifiants de test des spécifications (`XX-Tnn`) avec le code, puis relecture des noms de tests pour retrouver ceux qui ne portent pas l'identifiant.
- Recherche de mots-clés pour les fonctions promises (arrondi, regroupement, obligations, journal de sécurité).
- Limite : je n'ai relu ni le corps de chaque test ni les propriétés qu'il vérifie. Un nom de test qui correspond à une exigence ne prouve pas que le test la couvre entièrement. Les lignes marquées « à confirmer » demandent cette relecture.

## 2. Résultat en une phrase

Les tests passent, mais trois choses ne sont pas fiables : la traçabilité exigence → test n'est pas mécanisable, la conservation est annoncée terminée alors que la moitié de sa spécification n'est pas codée, et plusieurs tests du hasard et du journal ne sont pas écrits.

## 3. Écarts

### 3.1 Exigences sans code (priorité haute)

La feuille de route déclarait l'étape 12 « terminée ». Le `Ledger` (`crates/kernel/src/ledger.rs`) implémente créer, détruire, transférer, vérifier et les unités indivisibles. Il n'implémente pas :

| Exigence de `conservation.md` | Contenu | Tests concernés |
| --- | --- | --- |
| CO-I3 | affaires par détenteur | CO-T02 |
| CO-I4 | arrondi du prélèvement au prorata (Q3) | CO-T03, CO-T04, CO-T06 |
| CO-I5 | regroupement au-delà de N_max (Q5) | CO-T05, CO-T19 |
| CO-I8 | étiquettes de provenance | CO-T09 |
| CO-I9, CO-I10 | obligations, dettes, accord de paiement (Q6) | CO-T14, CO-T15, CO-T16 |
| Q2 | conversion d'affichage de l'unité indivisible | CO-T20 |

Ces points ont été décidés par JF le 2026-11-21 (Q3, Q5, Q6) mais n'existent pas en code. Le choix « économie minimale » du monde jouet peut justifier le report, mais aucun document ne le consigne. **Décision de JF du 2026-11-23 : report à la phase 3 (porte G3)**, consigné dans la feuille de route et dans `conservation.md`, section 10. G1 n'exige que CO-I2, pas la provenance.

### 3.2 Tests absents alors que le code existe (priorité moyenne)

| Spécification | Tests non retrouvés | Remarque |
| --- | --- | --- |
| Hasard | HC-T03 (fils d'exécution), HC-T05 (uniformité), HC-T06 (indépendance), HC-T15 (TestU01), HC-T10 (fréquence ; seuls les bords sont testés) | HC-T03 et HC-T10 déjà connus ; HC-T05 et HC-T06 ne figuraient pas dans la liste de l'étape 6 |
| Temps | TL-T03a, TL-T03b, TL-T04 à TL-T08, TL-T12, TL-T13 | régimes, lookahead, bulles : reportés par la feuille de route ; TL-T13 non listé |
| Journal | JI-T07 (horloge falsifiée), JI-T08 (journal v1 lu après v2), JI-T12 (bulles), JI-T13 (banc) | à confirmer pour JI-T07 et JI-T16 |
| Journal | JI-T09, JI-T10 (journal de sécurité) | aucune trace de journal de sécurité dans le code |
| Entités | EN-T28 (banc G1) | reporté à l'étape 15 |

### 3.3 Traçabilité (priorité moyenne)

Des tests existent mais ne citent pas l'identifiant de l'exigence : par exemple `philox_matches_the_random123_reference_vectors` (HC-T11), `each_key_field_changes_the_value` (HC-T04), `evaluation_order_does_not_matter` (HC-T02), `tick_order_is_total_and_stable` (HC-T13), `equal_order_keys_are_broken_by_ascending_identifier` (HC-T18), `widths_are_enforced_without_truncation` (HC-T17). Le recoupement automatique ne peut donc pas dire quelle exigence reste sans test. La règle « chaque exigence devient un test » n'est pas vérifiable par machine aujourd'hui.

### 3.4 Écarts de conception (priorité moyenne)

- Le `Ledger` désigne les détenteurs par `String`, alors que la règle du noyau demande des identifiants d'entités. Le monde jouet le contourne par `holder_id` (conversion de `u64`).
- `ReasonId(u32)` n'est pas relié à l'identifiant textuel du registre (EN-I10, point (a) de l'étape 13).
- Les `components` des faits de création sont consignés mais jamais lus (point (b)).
- `RegionEntities::destroy` ne purge pas les tables de composants : l'appelant doit le faire (EN-I11, point (c)). Le test EN-T22 vérifie seulement que la purge est possible, pas qu'elle est faite.
- La mine déclare une panne saisie à la main (gelé jusqu'à G1, déjà consigné).

### 3.5 Documents (priorité basse)

- Intitulé « Étape en cours » périmé dans la feuille de route : corrigé le 2026-11-23.
- Mention « étape terminée » de l'étape 12 trompeuse : complétée le 2026-11-23 par un renvoi à cet audit.
- Étapes 6, 8, 10 : « correction de la spécification à faire », toujours en attente.
- `temps-logique-et-ticks.md` : 3 115 mots, au-dessus du plafond (dette connue).

## 4. Ce qui est solide

- Le chaînage, le JSON canonique, les instantanés, le rejeu et `region.checkpointed` ont des tests nommés (JI-T01 à T06, T14, T15, T17, T18, T20).
- L'allocation d'identifiants, le cycle de vie, les composants et les échéances ont leurs tests EN-T01 à T09, T15 à T25, T30, T31.
- Le format des faits est versionné (`envelope_version`, `type_version` dans `schemas/facts/envelope.schema.json`).
- Le hasard à compteur reproduit les vecteurs de référence Random123 pour Philox ; les cinq champs de clé, les bornes et le refus d'un tirage inconnu sont testés.
- Le monde jouet teste HC-T09, TL-T09, JI-T04, CO-T12, CO-T13.

## 5. Ordre de correction proposé

1. **Conservation (3.1)** : fait, report à la phase 3 décidé par JF le 2026-11-23 ; le banc G1 (CO-T11) ne teste que CO-I2.
2. **Rendre la traçabilité mécanisable** (3.3) : nommer chaque test avec l'identifiant de son exigence, puis ajouter à `verifier.sh` une liste « exigences sans test » avec une liste de reports explicites. Cela touche l'outillage : à valider par JF.
3. **Écrire les tests du hasard** (HC-T03, T05, T06, T10, T15) avant le banc G1, car G1 s'appuie sur la qualité statistique.
4. **Corriger les spécifications des étapes 6, 8, 10**, puis découper `temps-logique-et-ticks.md`.
5. **Régler les points (a), (b), (c)** de l'étape 13 et le type des détenteurs du `Ledger`.
6. **Journal de sécurité** (JI-T09, T10) : décider s'il est requis pour G1.
