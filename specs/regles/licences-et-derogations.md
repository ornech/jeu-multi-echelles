# Règle : licences et dérogations

- Statut : validée par JF le 2026-11-26
- Date : 2026-11-25
- Porte visée : G2 (première règle sourcée). Cas d'usage : `specs/cas-usage/C7-embargo.md`
- Type : décision d'acteur (typologie du 2026-11-25 ; décisions des PNJ : `docs/decisions/2026-11-25-decisions-pnj-par-regle.md`, D2). Forme : `docs/decisions/2026-11-25-forme-de-calcul-des-regles.md`
- Clé de la règle : `licence_decision` ; version 1
- Règle sœur : `specs/regles/droits-de-douane-et-contournement.md` (conséquence).

## Vue d'ensemble

- Objet : une autorité (PNJ) décide d'accorder ou de refuser une licence qui dispense un flux de marchandise de la restriction de sa juridiction.
- Entités et variables d'état : l'autorité et son statut (organisation), le demandeur, la demande (produit, origine, masse), la licence accordée ou refusée.
- Échelles touchées : individu (le demandeur), organisation (l'autorité et son statut), géopolitique (la politique de la juridiction).
- Régime temporel : sans mémoire ; une décision par demande.
- Déclenchement : fait `licence.requested` (à définir), émis par le validateur d'intentions à partir de l'intention d'un joueur, ou par une règle pour un PNJ demandeur.

## Concepts

- Ce qui émerge : une politique maintenue sans interdiction générale (le régime de licences prolonge la restriction), la faveur et la corruption possibles, la dépendance du marchand à l'autorité. Rien de cela n'est codé ici.
- Ce que les acteurs perçoivent : la décision de l'autorité ; le critère exact du statut n'est connu du demandeur que par ce qu'il en a appris (croyance).
- Part d'aléa : aucune.

## Détails

### Propriétés

Lues : statut de l'autorité (table critère → décision), classe du demandeur, classe de produit, classe d'origine. Écrites : l'état de la demande (un seul propriétaire, cette règle : A2).

### Forme de calcul

Consultation d'une table (opération `lookup` de la forme restreinte) : (classe du demandeur, classe de produit, classe d'origine) dans la table du statut de l'autorité → accordée (1) ou refusée (0). Une combinaison absente de la table est une erreur, sans valeur de repli. La table est une donnée du monde (le statut de l'organisation), jamais une valeur de la règle ; la règle ne contient aucun nombre.

### Paramètres

Aucun. Les valeurs du statut (qui obtient une licence) sont des données du monde, déclarées par chaque scénario ou par l'état initial.

### Faits produits

- `licence.granted` et `licence.denied` (à définir) : décision pour la demande ; faits `world` avec `produced_by` = (`licence_decision`, 1), émetteur : cette règle (D2).
- Lu : `licence.requested` (à définir). Aucun n'existe dans `schemas/facts/` : ils sont créés avec le code, après validation (C4).

## Sources

- Source principale : `heckscher1922continental`, Part II, chap. V, section « Disappearance of the French Colonial Empire » (une phrase : les licences prolongent la politique des Orders in Council après leur annulation de 1809 ; lecture par résumé, le chapitre ne dit ni qui accorde, ni selon quels critères) : page à préciser ; JF a écarté la recherche des pages le 2026-11-25 (décision `sourcage-par-question`, Q3).
- Fiction documentée, provisoire : non.
- Passage du texte au modèle : repris, l'existence d'un régime de licences discrétionnaires qui maintient la politique quand l'interdiction générale est levée. Simplifié : la décision suit une table du statut, sans négociation ni contrepartie. Simplification provisoire : remplacée par une décision qui pèse contreparties, faveurs et pressions (modèle de négociation de l'autorité). Non repris : le nombre de licences, les contreparties exigées, le détail des conditions (hors périmètre de cette version).
- Statut de la source : `heckscher1922continental` est a-verifier ; lecture partielle le 2026-11-25 (Part II chap. V). Cas historique rattaché : Blocus continental, avec la règle sœur `import_duty` (DD-M1 et DD-M2 ; DD-M3 est sans source depuis le 2026-11-27) ; le cas compte trois motifs (décision `motifs-par-cas-et-pages-facultatives`).

## Validation

Scénarios dans `crates/kernel/tests/features/licences.feature` (écrit le 2026-11-26, validé par JF le 2026-11-27).

| Id | Motif | Origine |
| --- | --- | --- |
| LI-M1 | Après l'annulation de la mesure générale, la politique se maintient par la manière d'accorder les licences (« their policy was continued without any change by the manner in which licences were granted ») | Heckscher, Part II, chap. V, section « Disappearance of the French Colonial Empire » |

Tests techniques : reproductibilité, émission refusée pour un autre émetteur que la règle, refus au chargement d'une forme qui contiendrait un nombre.

## Décisions du joueur

Le joueur choisit de demander une licence, ou de s'en passer (conformité, détour ou fraude : C7, E6). La décision de l'autorité est automatique (PNJ).

## Questions ouvertes

1. Motifs : cette règle porte LI-M1 seul ; R4 est satisfaite au niveau du cas (trois motifs avec `import_duty` : décision `2026-11-26-motifs-par-cas-et-pages-facultatives.md`). Le critère de la table du statut est une décision de conception.
2. Effet d'une licence sur le droit : la règle `import_duty` (validée) ne lit pas les licences. Faire dispenser une licence du droit modifierait cette spécification : décision de JF.
3. Qui émet `licence.requested` pour un PNJ demandeur : une règle de décision du demandeur, à spécifier plus tard.
