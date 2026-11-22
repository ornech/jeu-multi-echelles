# Jeu d'étapes des `.feature` (A, B, C appliquées à la règle 1 de `journal_de_bord` ; D, E, F non appliquées)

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

## Étapes appliquées (règle 1 de `journal_de_bord`) : faits créés en coulisse

Les étapes A, B, C sont définies dans `crates/kernel/tests/acceptance.rs`. Chacune enregistre, en plus des faits du tableau, des faits que le scénario ne nomme pas. Tous portent le motif de création `reference_world` et le tick 100. Un lieu ou un personnage déjà créé n'est pas recréé.

| Étape | Faits créés en coulisse | Motif |
| --- | --- | --- |
| A. `le vaisseau "Aube"` | `place.creation.completed` du lieu de base « B1 », s'il n'existe pas | l'immatriculation exige un lieu d'amarrage existant (`moored_at`) |
| | `character.creation.completed` de « propriétaire de Aube », à B1 | l'immatriculation exige un propriétaire existant ; le scénario n'en nomme aucun, donc un personnage anonyme |
| | dans `vessel.registration.completed` : le lieu « Aube (lieu) », les systèmes et composants de la recette du premier type de vaisseau, l'identité permanente `PI-<id>`, le pavillon `reference_flag` | le validateur exige que les systèmes suivent la recette du type ; identité et pavillon sont des champs obligatoires du fait, sans valeur de scénario |
| B. `le journal de "Alma", dont l'original est à bord de "Aube"` | `place.creation.completed` de B1, s'il n'existe pas | le personnage est créé à un lieu existant |
| | `character.creation.completed` de « Alma », à B1, s'il n'existe pas | le titulaire des droits doit exister avant le journal |
| C. `le robot "R1", qui sert le journal de "Alma"` | dans `robot.creation.completed` : la prise d'interface « R1 (prise) », de type `vessel`, et le lieu du robot, qui est le lieu du vaisseau où est l'original | la création d'un robot crée aussi sa prise d'interface (identifiant distinct exigé) ; le robot est placé là où il sert |

L'ordre des faits est celui exigé par le validateur : lieu, personnage, vaisseau, journal, robot.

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
