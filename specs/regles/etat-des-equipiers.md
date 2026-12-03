# Règle : état des équipiers et signes de comportement

- Statut : proposée (à valider par JF) ; seule la fatigue est sourcée, les autres valeurs sont des décisions de conception provisoires
- Date : 2026-12-02
- Porte visée : G3 ; ne compte pour aucune porte tant qu'aucun cas historique n'y est rattaché
- Suppose : `specs/regles/fatigue.md` (validée), `docs/decisions/2026-11-20-moral-loyaute-remuneration.md` (acceptée), `docs/decisions/2026-11-20-facteurs-humains.md` (acceptée), `specs/regles/depart-pour-privation.md` (privation)
- Règle : `regles/crew_state.toml` (créée après validation)
- Scénarios : `crates/kernel/tests/features/etat_des_equipiers.feature` (créé après validation)

## Vue d'ensemble

- Objet : cinq jauges d'un équipier PNJ se traduisent en une bande (normale, dégradée, critique), puis en signes visibles et en effets sur l'exécution des ordres.
- Entités et variables d'état : jauges entières de 0 à 1 000, une bande par jauge, une bande globale.
- Échelles touchées : individu ; équipage par agrégation.
- Régime temporel : seuil.
- Déclenchement : quand un fait modifie une jauge ou qu'un ordre est donné à l'équipier.

## Les cinq jauges

| Jauge | Origine | Statut |
| --- | --- | --- |
| fatigue | `specs/regles/fatigue.md` | RÉEL pour seuil et repère ; échelle de conception |
| faim | privation de nourriture calculée par la règle de privation (`specs/regles/depart-pour-privation.md`) | RÉEL (calcul existant), seuils de conception |
| santé | faits de blessure et de maladie des règles de systèmes du vaisseau et de soins (à spécifier) ; ici, valeur reçue en entrée | DÉCISION DE CONCEPTION, provisoire |
| stress | menace perçue et fatigue (voir ci-dessous) | DÉCISION DE CONCEPTION, provisoire |
| loyauté | décision acceptée : plusieurs destinataires (capitaine, organisation, camarades) ; ici, loyauté envers l'émetteur de l'ordre | selon décision acceptée |

Le moral reste tel que décrit par la décision acceptée ; cette règle n'y touche pas.

## Détails

### Bandes (identiques pour toutes les jauges)

- Normale : niveau < 500.
- Dégradée : 500 ≤ niveau < 800.
- Critique : niveau ≥ 800.
- Pour la loyauté, la bande se lit à l'envers : normale ≥ 500, dégradée 300 à 499, critique < 300.
- Origine : 500 correspond au repère de performance sourcé de la fatigue (`williamson2000moderate`, 17 à 19 h d'éveil) ; 800 est une DÉCISION DE CONCEPTION. Tous provisoires, sauf le point 500 de la fatigue.

### Stress

`stress = min(1 000, menace + fatigue / 2)` ; la menace est le niveau d'un fait de menace perçue par l'équipier (croyance), qui se dissipe de 100 par heure du monde. Valeurs : DÉCISION DE CONCEPTION, provisoires ; phénomène remplaçant : un modèle sourcé de stress et de performance (aucune source lue à ce jour).

### Effets sur l'exécution d'un ordre

Bande globale = la pire des bandes des jauges de l'équipier.

- Normale : exécution à vitesse normale.
- Dégradée : durée d'exécution multipliée par 1,5. Repère : « jusqu'à 50 % plus lents » (`williamson2000moderate`), repris comme ordre de grandeur pour toutes les jauges.
- Critique : durée multipliée par 2 ; l'équipier refuse un ordre non vital, et accepte un ordre vital émis par son capitaine. Valeurs de conception, provisoires.

Un ordre est vital quand une règle de sécurité du vaisseau le déclare comme tel (à spécifier ; hors périmètre ici).

### Signes visibles (faits sans valeur de jauge)

| Jauge | Dégradée | Critique |
| --- | --- | --- |
| fatigue | bâille, ralentit | s'endort au poste |
| faim | irritable, grappille | vole des vivres |
| santé | boite, grimace | s'effondre |
| stress | tendu, mains qui tremblent | panique, désobéit |
| loyauté | murmure, évite le capitaine | refuse l'autorité |

Le serveur émet un fait `crew.sign_emitted` (équipier, signe, tick) sans valeur de jauge. Le client l'affiche ; il ne calcule rien.

## Concepts

- Ce qui émerge : un équipage épuisé, affamé ou apeuré devient lent, puis insubordonné, sans règle propre à chaque cas.
- Ce que les acteurs perçoivent : seulement les signes. Le robot personnel les interprète et peut se tromper.
- Part d'aléa : aucune.

## Sources

- Fatigue : `vandongen2003cumulative`, `williamson2000moderate` (voir `specs/regles/fatigue.md`).
- Fiction documentée, provisoire : non. Faim : réutilise une règle existante. Santé, stress, seuil de bande critique, durée d'exécution : DÉCISIONS DE CONCEPTION provisoires.

## Validation

- Cas historique rattaché : aucun.
- Garanties attendues : bandes aux seuils 500 et 800 ; bande globale = la pire ; multiplicateurs 1, 1,5 et 2 ; refus en critique d'un ordre non vital ; aucune valeur de jauge dans la vue du client.

## Décisions du joueur

- Aucune par cette règle : elle ne s'applique qu'aux équipiers PNJ, que le joueur observe par leurs signes.
