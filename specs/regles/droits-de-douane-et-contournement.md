# Règle : droits de douane à l'importation et part contournée

- Statut : validée par JF le 2026-11-25
- Date : 2026-11-25
- Porte visée : G2 (première règle sourcée). Cas d'usage : `specs/cas-usage/C7-embargo.md`
- Type : conséquence (typologie du 2026-11-25). Forme : `docs/decisions/2026-11-25-forme-de-calcul-des-regles.md`
- Clé de la règle : `import_duty` ; version 1
- Règle sœur : les licences et dérogations (motif 3) forment une règle de décision d'acteur, spécifiée à part.

## Vue d'ensemble

- Objet : quand un flux de marchandise franchit la frontière d'une juridiction qui a décrété un tarif, la règle calcule le droit dû sur la part déclarée et la part qui contourne le droit.
- Entités et variables d'état : le flux (produit, origine, masse), le tarif en vigueur de la juridiction (fait décrété, donnée du monde, jamais valeur de la règle), le droit dû, la masse contournée.
- Échelles touchées : géopolitique (la juridiction décrète) et station (le marché reçoit la marchandise).
- Régime temporel : sans mémoire ; la règle s'évalue une fois par flux franchissant la frontière. L'effet du droit sur le prix relève d'une autre règle.
- Déclenchement : fait `goods.flow.arrived` (à définir), émis par le noyau à l'arrivée d'un flux ; lecture du tarif en vigueur à ce tick.

## Concepts

- Ce qui émerge : l'écart de prix entre marché d'origine et marché d'arrivée, la contrebande organisée, le déplacement des routes. Rien de cela n'est codé ici.
- Ce que les acteurs perçoivent : le tarif annoncé et le droit réclamé ; la masse contournée n'est connue que par inspection (croyance, jamais la vérité du moteur).
- Part d'aléa : aucune. La part contournée est une proportion déterministe du flux.

## Détails

### Propriétés

Lues : masse du flux, classe de produit, classe d'origine (colonie nationale ou étrangère), taux de droit du tarif en vigueur pour (produit, origine). Écrites : droit dû, masse contournée du flux (un seul propriétaire, cette règle : A2).

### Forme de calcul (syntaxe d'écriture à fixer avec le fichier de règle)

1. Masse contournée = masse du flux × part contournée, quotient entier arrondi vers le bas.
2. Masse déclarée = masse du flux − masse contournée. Le total se conserve exactement : aucune masse perdue à l'arrondi.
3. Droit dû = masse déclarée × taux, quotient entier par l'unité de masse du tarif, arrondi vers le bas.

Règle d'arrondi par défaut proposée pour le noyau : vers le bas, déclarée dans chaque quotient. C'est une convention d'implémentation qui ne change aucune valeur du monde.

### Paramètres

| Paramètre | Valeur | Statut | Provisoire |
| --- | --- | --- | --- |
| unité de masse du tarif | 100 kg | SOURCE À VÉRIFIER (tarifs français de 1802 et 1806, exprimés par 100 kg) ; page non localisée, relecture écartée par JF le 2026-11-25 | non |
| part contournée du flux | 200 pour mille (valeur au choix de Claude, déléguée par JF le 2026-11-25) | DÉCISION DE CONCEPTION ; sourçage écarté par JF le 2026-11-25 | oui : remplacée par une proportion issue d'une série sourcée de contrebande (ou d'une règle liant la part contournée à l'écart de prix) |

Le tarif lui-même (taux par produit et origine) n'est pas un paramètre de la règle : c'est un fait décrété par la juridiction, donc une donnée du monde. Les valeurs historiques entrent dans les scénarios comme faits de départ.

### Faits produits

- `duty.assessed` (à définir) : droit dû pour le flux ; émetteur : cette règle.
- `goods.flow.evaded` (à définir) : masse contournée pour le flux ; émetteur : cette règle.
- Lu : `goods.flow.arrived` ; `tariff.decreed` (émis par le validateur d'intentions à l'acceptation d'un décret ; à définir). Ni l'un ni l'autre n'existe dans `schemas/facts/` : ils sont créés avec le code, après validation (C4).

## Sources

- Source principale : `heckscher1922continental`, Part II, chap. I, section « French customs policy » (tarifs de 1802, 1803, 1806) : page à préciser.
- Contournement (existence et proportion) : source `aucune` ; DÉCISION DE CONCEPTION, provisoire ; sourçage écarté par JF le 2026-11-27. La phrase auparavant citée (Part II, chap. III, « Colonial carrying trade ») porte sur des transporteurs neutres contournant les règles maritimes britanniques, non sur les douanes françaises : citation retirée.
- Fiction documentée, provisoire : non. La part contournée est une simplification provisoire au sens de CLAUDE.md (la règle est écrite sous sa forme définitive ; seule la valeur d'entrée est provisoire). R5 ne s'applique pas : elle exclut les comportements économiques.
- Passage du texte au modèle : repris, le droit calculé par unité de masse et différencié par origine, qui monte d'un tarif à l'autre. Simplifiés : une seule part contournée, indépendante du niveau du droit ; une seule monnaie par juridiction. Ces deux simplifications sont provisoires : la part indépendante du niveau du droit sera remplacée par une règle liant la part contournée à l'écart de prix ; la monnaie unique, par les monnaies et changes de chaque juridiction. Le `.feature` porte `@simplification` sur la première (DD-M3) ; la seconde est sans effet sur les scénarios (une seule monnaie). Non repris : remboursement des droits à la réexportation (3,5 % conservés), hors périmètre de cette version.
- Statut des sources : `heckscher1922continental` est a-verifier ; texte en ligne lu en partie le 2026-11-25 (chapitres de la Part II seulement). Les pages exactes ne sont pas localisées : JF a écarté leur recherche le 2026-11-25 (décision `sourcage-par-question`, Q3).

## Validation

Scénarios dans `crates/kernel/tests/features/droits_de_douane.feature` (écrit le 2026-11-25, validé par JF le 2026-11-27). Motifs à reproduire :

| Id | Motif | Origine |
| --- | --- | --- |
| DD-M1 | Escalade : le même flux paie un droit plus élevé sous le tarif de 1806 que sous celui de 1802-1803 | Heckscher, Part II, chap. I |
| DD-M2 | Différence d'origine : à tarif égal, un flux étranger paie plus qu'un flux national | idem |
| DD-M3 | Contournement : une part du flux ne paie rien ; le total se conserve | aucune : décision de conception (JF, 2026-11-27) ; ne compte pas comme motif d'un cas historique |

Les valeurs de scénario pour M1 et M2 viennent du texte (par exemple sucre brun : 50 et 75 francs par 100 kg en 1802-1803, 80 et 100 en 1806). Les valeurs de M3 dépendent du paramètre provisoire. Tests techniques : conservation de la masse (déclarée + contournée = flux), reproductibilité, refus au chargement d'une forme qui contiendrait un nombre.

## Décisions du joueur

L'activité touche le joueur de deux façons : décréter un tarif (décision de faction, via une intention) et choisir de se conformer ou de frauder (C7, E6). Le calcul du droit lui-même est automatique.

## Questions ouvertes

1. Qui émet `goods.flow.arrived` : le noyau (hypothèse retenue à la validation, à confirmer avec la règle de transport).
