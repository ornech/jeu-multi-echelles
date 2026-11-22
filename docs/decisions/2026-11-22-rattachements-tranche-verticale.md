# Décision : rattachements de la tranche verticale (joueur, droits sur le journal, robot, lieu)

- **Date** : 2026-11-22
- **Statut** : proposée
- **Concerne** : `2026-11-21-journal-original-copie-acces.md` (OC 1, OC 3) ; `2026-11-22-personnage-unique-et-journal-transmis.md` (PU 1, PU 5, PU 7) ; `2026-11-21-complement-robot-assistant.md` ; `2026-11-21-succession-et-captivite.md` ; `2026-11-21-acces-interfaces-topologie.md` ; `specs/noyau/mcd-tranche-verticale.md`
- **Origine** : décisions de JF du 2026-11-22 (retour sur le MCD de la tranche verticale)
- **Portée** : précise comment lire les décisions acceptées pour la tranche verticale. Aucune décision acceptée n'est modifiée ; les changements éventuels de ces dernières passent par `/changer-decision` après acceptation de la présente.

## Décision

1. **Joueur et personnage.** Le joueur est un compte, hors du monde ; il contrôle un seul personnage à la fois (A1, PU 1). Dans les décisions existantes, « le joueur » se lit « le personnage du joueur » dès qu'il s'agit d'un lien dans le monde (propriété, fidélité, droits, position).
2. **Droits et emplacement du journal : deux associations distinctes.**
   - Les **droits** sur le journal sont détenus par un **personnage**.
   - OC 3 (« lié au vaisseau et au capitaine ») décrit l'**emplacement physique de l'original**, dans un vaisseau, et non le détenteur des droits.
3. **Abandon (lecture (a) du MCD, C1).** Après un abandon, l'original **reste dans le vaisseau**. Le successeur détient les droits et la copie du robot ; il lit l'original par un chemin d'interfaces s'il y a accès (`2026-11-21-acces-interfaces-topologie.md`, point 5). PU 5 (le vaisseau reste à l'ancien personnage) et OC 1 (original dans le vaisseau) sont ainsi lus ensemble.
4. **Robot.** Le robot est fidèle au personnage qui détient les droits sur le journal : la fidélité est **déduite** des droits (robot, journal servi, détenteur des droits) ; elle n'a ni fait ni association propres. Un seul fait lie le robot au journal qu'il sert, à sa mise en service. Un robot par personnage dans la tranche verticale. Cela remplace, pour la tranche, la lecture « fidèle au joueur » du complément robot (C3, Q2).
5. **Lieu.** Un vaisseau est un lieu mobile. « À bord » signifie « se trouver dans le lieu du vaisseau » (Q9). L'immatriculation d'un vaisseau crée son lieu : un seul fait les porte.
6. **Pièces déclaratives.** Les types « manifeste » et « données de vol » ont pour source la déclaration de JF du 2026-11-22 : le robot ajoute ces pièces pour les échanges avec les autorités. Leur rattachement (journal, entrée, vaisseau) n'est **pas tranché**.

## Conséquences

- Le lien « robot – vaisseau » reste sans fondement : le robot est lié au personnage, pas au vaisseau (annulation de l'« affectation du robot au vaisseau », 2026-11-22).
- `assign_robot` (code existant) et la phrase d'étape « le vaisseau avec son capitaine et son robot » ne se modifient pas tant que JF n'a pas accepté cette décision et demandé la reprise du code et des `.feature`.
- Le glossaire reçoit les termes de la section « Rattachements de la tranche verticale (provisoire) ».

## Faits proposés (noms, sans code)

Convention : `domaine.objet.verbe_au_passé` ; faits émis par le moteur du monde ou le système, jamais par un acteur. Noms provisoires, figés au codage de la règle qui les porte.

| Lien | Création | Fin ou changement |
| --- | --- | --- |
| 2. Droits sur le journal (personnage) | `logbook.rights.granted` (premier détenteur) | `logbook.rights.transferred` (existant) |
| 2. Emplacement de l'original (vaisseau) | `logbook.original.placed` | aucun prévu : l'original reste dans le vaisseau (point 3) ; un déplacement exigerait un fait à nommer |
| 4. Robot lié au journal qu'il sert | `robot.logbook.linked` (à la mise en service du robot) | `robot.body.destroyed` (existant) ; aucun fait de fidélité : elle suit `logbook.rights.transferred` |
| 5. Position dans un lieu | `character.place.entered` | `character.place.left` |
| 5. Vaisseau et son lieu | `vessel.registration.completed` (immatriculation ; crée aussi le lieu du vaisseau) | aucun prévu |

Aucun fait d'immatriculation n'existait au glossaire ni dans `2026-11-20-identite-vaisseau.md` ; `vessel.registration.completed` est un nom proposé. Choix du nom de `robot.logbook.linked` : il dit le lien créé (robot vers journal) sans prétendre à une fidélité, qui est dérivée.

## Points ouverts

Voir `specs/noyau/mcd-tranche-verticale.md`, section 5 (contradictions et cardinalités restantes, avec leur déclencheur).
