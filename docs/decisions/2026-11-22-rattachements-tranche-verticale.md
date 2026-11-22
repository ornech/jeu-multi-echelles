# Décision : rattachements de la tranche verticale (joueur, droits sur le journal, robot, lieu)

- **Date** : 2026-11-22
- **Statut** : acceptée
- **Concerne** : `2026-11-21-journal-original-copie-acces.md` (OC 1, OC 3) ; `2026-11-22-personnage-unique-et-journal-transmis.md` (PU 1, PU 5, PU 7) ; `2026-11-21-complement-robot-assistant.md` ; `2026-11-21-succession-et-captivite.md` ; `2026-11-21-acces-interfaces-topologie.md` ; `specs/noyau/mcd/` ; `specs/noyau/mcd-tranche-verticale.md`
- **Origine** : décisions de JF du 2026-11-22 (retour sur le MCD de la tranche verticale, validé le même jour)
- **Portée** : précise comment lire les décisions acceptées pour la tranche verticale. Aucune décision acceptée n'est modifiée ; les changements éventuels de ces dernières passent par `/changer-decision`.

## Où vit le détail

- Structure (entités, associations, cardinalités, contraintes) : les 6 vues `specs/noyau/mcd/*.mcd`. Elles font foi.
- Choix de JF, série par série : relevé des réponses du dossier `specs/noyau/mcd/` (fichier « reponses »).
- Fait créateur, fait terminateur, source et exigences testables de chaque association : `specs/noyau/mcd-tranche-verticale.md`.

La présente décision ne recopie rien de cela. Elle consigne seulement la lecture des décisions acceptées et les faits nouveaux.

## Décision

1. **Joueur et personnage.** Le joueur est un compte, hors du monde ; il contrôle un seul personnage à la fois (A1, PU 1). Dans les décisions existantes, « le joueur » se lit « le personnage du joueur » dès qu'il s'agit d'un lien dans le monde. Vue 1, association CONTRÔLER ; relevé, série 1.
2. **Droits et emplacement du journal.** Deux associations distinctes : les droits sont détenus par un personnage (DÉTENIR_DROITS) ; OC 3 décrit l'emplacement de l'original dans un vaisseau (PLACER_ORIGINAL). Vue 4 ; série 9.
3. **Abandon.** L'original reste dans le vaisseau ; le successeur détient les droits et lit l'original par un chemin d'interfaces s'il y a accès. Vues 3 et 4.
4. **Robot.** La fidélité du robot est déduite (robot, journal servi, détenteur des droits) ; elle n'a ni fait ni association propres. Elle remplace, pour la tranche, la lecture « fidèle au joueur » du complément robot. La copie du robot est une notion dérivée : les entrées du journal servi jusqu'à la date de synchronisation de SERVIR_JOURNAL ; elle n'est pas une entité. Vue 4 ; série 9.
5. **Lieu.** Un vaisseau est un lieu mobile ; « à bord » signifie « se trouver dans le lieu du vaisseau ». L'immatriculation crée le lieu. Vues 2a et 3 ; série 7.
6. **Pièces déclaratives.** Tranché : les pièces (manifeste, données de vol, plan de vol) sont rattachées au journal (JOINDRE_PIÈCE). Vue 4 ; séries 10 et 11.

## Conséquences

- Le lien « robot – vaisseau » n'existe pas : le robot est lié au journal qu'il sert.
- `assign_robot` (code existant) et la phrase d'étape « le vaisseau avec son capitaine et son robot » ne se modifient pas tant que JF n'a pas accepté cette décision et demandé la reprise du code et des `.feature`. La liste des impacts et la reformulation proposée de l'étape figurent à la section 4 de `specs/noyau/mcd-tranche-verticale.md`.
- Le glossaire reçoit les termes de la section « Termes du MCD de la tranche verticale (provisoire) ».

## Faits proposés (noms, sans code)

Convention : `domaine.objet.verbe_au_passé` ; faits émis par le moteur du monde ou le système, jamais par un acteur. Noms provisoires, figés au codage de la règle qui les porte.

| Association (vue) | Création | Fin ou changement |
| --- | --- | --- |
| DÉTENIR_DROITS (4) | `logbook.rights.granted` | `logbook.rights.transferred` (existant) |
| PLACER_ORIGINAL (4) | `logbook.original.placed` | aucun prévu |
| SERVIR_JOURNAL (4) | `robot.logbook.linked` | `robot.body.destroyed` (existant) |
| SE_TROUVER_PERSONNAGE (3) | `character.place.entered` | `character.place.left` |
| CONSTITUER_LIEU (2a) | `vessel.registration.completed` (cite le lieu qu'il constitue ; modifié par `2026-11-22-le-vaisseau-cite-son-lieu.md`) | aucun prévu |

Aucun fait d'immatriculation n'existait au glossaire ni dans `2026-11-20-identite-vaisseau.md`. `robot.logbook.linked` dit le lien créé sans prétendre à une fidélité, qui est dérivée.

## Points ouverts

Aucune question tranchée n'est reprise. Les questions ouvertes (arbitrage entre niveaux de juridiction, nature du journal secret C5) figurent à la section 5 de `specs/noyau/mcd-tranche-verticale.md`, avec leur déclencheur.
