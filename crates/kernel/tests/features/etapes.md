# Jeu d'étapes des `.feature` (proposition, non appliquée)

Origine : section 4 de `specs/noyau/mcd-tranche-verticale.md` (impacts du MCD validé). Convention d'écriture : `docs/decisions/2026-11-22-workflow-gherkin.md`, section 9. Ce fichier est le seul endroit où le jeu d'étapes est décrit.

La reformulation « dont "R1" est le robot » est refusée : ambiguë, et elle impose tout le décor à chaque règle. Convention retenue : `docs/decisions/2026-11-22-workflow-gherkin.md`, section 9. Chaque étape est un `Étant donné` qui ne pose que des faits du monde ; une règle ne combine que celles dont elle a besoin.

| Étape | Faits qui la réalisent |
| --- | --- |
| A. `le vaisseau "Aube"` | `vessel.registration.completed` (le lieu du vaisseau est créé) |
| B. `le journal de "Alma", dont l'original est à bord de "Aube"` | `logbook.rights.granted` (droits à Alma), `logbook.original.placed` (original dans Aube) |
| C. `le robot "R1", qui sert le journal de "Alma"` | `robot.logbook.linked` (fidélité déduite, aucun fait de fidélité) |
| D. commandement : `"Alma" est capitaine de "Aube"`, `"Boris" est membre de l'équipage`, `"Boris" est désigné successeur par les statuts` | faits de commandement, d'équipage et de statuts : non nommés à ce jour, à proposer au codage |
| E. propriété : `"Alma" possède 500 crédits` | fait de crédit existant |
| F. présence à bord : `"Alma" est à bord de "Aube"` | `character.place.entered` (`character.place.left` pour quitter) |

Dépendances : B suppose A (l'original est placé dans un vaisseau immatriculé) ; C suppose B (le robot sert un journal existant).

Étapes utilisées, règle par règle :

| Fichier, règle | Étapes |
| --- | --- |
| `journal_de_bord`, entrées du robot (JB, OC 5) | A, B, C |
| `journal_de_bord`, entrée fausse du joueur (JB, point 2) | A, B |
| `journal_de_bord`, entrée non modifiable, seulement annotable (OC 8) | A, B ; le scénario « le robot ne peut pas modifier » ajoute C |
| `journal_de_bord`, original lisible à bord (OC 3) | A, B, F ; le captif hors du vaisseau : B et la présence ailleurs (F, `character.place.left`) |
| `journal_de_bord`, copie datée du robot (OC 2, SC 9) | A, B, C ; le captif sans son robot : présence ailleurs (F) |
| `journal_de_bord`, ravisseurs et copie (SC 7, 8, 9) | A, B, C et la captivité (fait à nommer) |
| `succession`, mort et désignation par les statuts (SC 1) | A, B, C, D |
| `succession`, abandon sans acceptation (SC 2, 6) | A, B, C, D |
| `succession`, seul le journal est transmis (PU 4, 5) | A, B, C, D, E ; le dernier exemple (détenir le journal sans autorité) : B et les statuts (D) seulement |
| `personnage`, un seul personnage (PU 1, 2) | premier exemple : A, B, C, D ; second exemple : le contrôle du joueur seulement |
| `memoire_robot`, mémoire d'un robot détruit (PU 7, SC 11) | A, B, C, E ; entrées et nouveau robot : étapes propres à la règle |

Les étapes de commandement (D) et de captivité n'ont pas de fait ni de nom arrêté : elles se proposent règle par règle, au codage.
