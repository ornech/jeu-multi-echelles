# Composant du noyau : canonicalisation directe

- Statut : à valider par JF
- Date : 2026-11-23
- Porte visée : G1
- Complète `specs/noyau/journal-et-instantanes.md` (validée, JI-I3) sans en modifier un invariant ; aucune décision acceptée n'est modifiée. Aucun `.feature` : la garantie est technique (empreintes identiques, coût), donc portée par des tests Rust (`docs/decisions/2026-11-22-methode-juste-a-temps.md`, section 6).

## 1. Objet

Aujourd'hui, la forme canonique d'une valeur (fait, état, en-tête) passe par un arbre intermédiaire : la valeur est d'abord convertie en `Value` (une allocation par nœud, une `BTreeMap` par objet), puis écrite en octets (`crates/kernel/src/canonical.rs`, `to_value` puis `Value::to_bytes`). Cet arbre est du coût pur : il est construit pour être écrit une fois, puis jeté. Il intervient dans chaque empreinte de fait (génération, vérification de chaîne) et dans chaque empreinte d'état.

Cette spécification fait écrire les octets canoniques **directement**, sans arbre intermédiaire, **sans changer un seul octet produit** : toutes les empreintes déjà calculées restent valides. Choix de JF du 2026-11-23 : option C2 (« canonicalisation directe, hachages identiques »), après profilage.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| Sérialisation canonique, mêmes octets sur toute plate-forme | JI-I3 |
| Rejeu et vérification de chaîne assez rapides | feuille de route, porte G1 ; premier rapport du banc (§4.2) |
| Noyau déterministe, sans état global | `.claude/rules/noyau.md` |

## 3. Invariants

- **CD-I1** Pour toute valeur sérialisable ayant une forme canonique, les octets de l'écriture directe sont identiques à ceux de l'ancien chemin (arbre `Value`). Aucune empreinte ne change : chaîne de faits, empreinte d'état, empreinte d'en-tête.
- **CD-I2** Les refus sont identiques à ceux de l'ancien chemin : flottant, octets, clé non textuelle sont refusés, jamais arrondis ; mêmes variantes d'erreur (`CanonicalError`).
- **CD-I3** L'ordre des clés est l'ordre des octets UTF-8 des clés, quel que soit l'ordre dans lequel la valeur les produit (champs d'une structure, entrées d'une table). Deux clés égales dans un même objet donnent le même résultat qu'aujourd'hui.
- **CD-I4** L'écriture directe n'alloue pas d'arbre : sa mémoire de travail est celle des octets produits plus un tampon par objet en cours, jamais une structure proportionnelle au nombre total de nœuds.
- **CD-I5** L'ancien chemin reste dans le code **comme oracle de test seulement** : aucune fonction publique ne l'appelle en production. (Il sert de référence à CD-T01 et CD-T02 ; sa suppression est possible quand un jeu d'octets de référence figé le remplace.)
- **CD-I6** Aucune dépendance nouvelle ; `no_std` + `alloc` conservés ; aucun hasard, aucune horloge.

## 4. Tests prévus

| Id | Invariant | Énoncé | Type |
| --- | --- | --- | --- |
| CD-T01 | CD-I1 | Sur N racines de hasard, les octets directs égalent ceux de l'ancien chemin pour des faits de tous les types, des états et un en-tête. | propriété |
| CD-T02 | CD-I1, CD-I3 | Pour des valeurs aux clés produites dans des ordres différents (permutation des champs d'entrée), les octets sont identiques entre eux et à l'oracle. | propriété |
| CD-T03 | CD-I1 | Un jeu d'octets et d'empreintes de référence, figé dans le dépôt, est reproduit exactement (les empreintes antérieures à ce changement restent valides). | exemple |
| CD-T04 | CD-I2 | Un flottant, des octets, un `i128`, une clé non textuelle sont refusés avec la même erreur que l'oracle, à toute profondeur (l'`i128` est refusé aujourd'hui : `Custom("i128 is not supported")`). | négatif |
| CD-T05 | CD-I1 | Cas limites d'écriture : chaîne vide, caractères d'échappement, caractères de contrôle, entiers extrêmes (`i64`, `u64`), objets et tableaux vides, variantes d'énumération. | exemple |
| CD-T06 | CD-I3 | Clés dupliquées dans un objet : même résultat que l'oracle. | exemple |
| CD-T07 | CD-I4 | Sur une valeur large (milliers d'entrées), le nombre d'allocations de l'écriture directe est inférieur à celui de l'oracle ; l'écart est mesuré, pas seulement affirmé. | mesure |

Les hachages de CD-T03 sont calculés **avant** de toucher au code, avec l'ancien chemin, puis vérifiés après : ils ne sont jamais recalculés pour faire passer le test.

## 5. Décisions

Aucune décision acceptée n'est modifiée : le format canonique (JI-I3) et le format des faits sont inchangés. Seul le chemin de production des octets évolue.

## 6. Cas limites

- Une structure dont les champs ne sont pas émis dans l'ordre des clés : l'écriture directe doit reclasser les champs (CD-I3), ce qui exige un tampon par objet ; c'est le seul coût résiduel.
- Une valeur sans forme canonique est refusée **avant** tout effet : l'ajout d'un fait n'est jamais partiellement chaîné (comportement actuel de `FactLog::append`, conservé).
- Un objet très large (état d'une région) : le tampon par objet croît avec cet objet seulement.

## 7. Questions ouvertes pour JF

- **Q1** Faut-il figer un jeu d'octets de référence (CD-T03) dans `tests/` dès cette étape ? Réponse de JF (2026-11-23) : oui, dans `tests/`, petit et lisible.
- **Q2** Garder l'ancien chemin comme oracle de test (CD-I5) ? Réponse de JF (2026-11-23) : oui, tant que le noyau évolue encore.

## 8. Non-objectifs

Changer le format canonique, ajouter un autre format (binaire), arbre de Merkle (reporté), parallélisme du hachage (B1, dans le banc).
