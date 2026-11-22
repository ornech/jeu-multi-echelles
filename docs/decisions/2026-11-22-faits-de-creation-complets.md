# Décision : faits de création complets, genre `world`, schémas corrigés en place

- **Date** : 2026-11-22
- **Statut** : acceptée, modifiée par 2026-11-22-version-installee-a-la-creation-du-robot.md et 2026-11-22-le-vaisseau-cite-son-lieu.md
- **Concerne** : `specs/noyau/entites.md` (Q6, points 2 et 3 : genre et émetteur des faits de création) ; `specs/noyau/mcd-tranche-verticale.md` ; `specs/noyau/mcd/` ; `2026-11-20-format-des-faits.md` ; `2026-11-20-faits-systeme-et-securite.md` ; `2026-11-22-rattachements-tranche-verticale.md` (tableau des faits proposés)
- **Origine** : décisions de JF du 2026-11-22 (retour sur le plan de branchement du code sur le MCD ; ordre de création, contenu des faits : contenu validé par JF par questions)
- **Portée** : aucune décision acceptée n'est modifiée. La présente décision précise, pour les faits de création, le tableau « Faits proposés » de `2026-11-22-rattachements-tranche-verticale.md`, qui reste provisoire.

## Décision

1. **Un fait de création porte tous les liens obligatoires de l'entité**, c'est-à-dire ceux de cardinalité (1,1) du MCD (`specs/noyau/mcd/`). Le monde ne viole jamais le MCD entre deux faits : une entité n'existe pas un instant sans l'un de ses liens obligatoires. Les liens de cardinalité (0,1) ou (0,N) sont posés par des faits de changement.
2. **Genre, émetteur, motif.** Les faits de création ont le genre `world`, sont émis par le moteur du monde et portent un motif nommé, identifiant d'un registre en données (par exemple « monde de référence »), jamais un texte (A12). Cela tranche `specs/noyau/entites.md`, Q6, points 2 et 3. Le point 4 (composants initiaux) reste ouvert.
3. **Schémas corrigés en place.** Aucun journal de faits n'étant encore conservé, un schéma de fait se corrige en place, sans nouvelle version. Le versionnement des schémas commencera avec la persistance.

## Ordre de création et faits de la tranche

Ordre (un lien obligatoire ne désigne qu'une entité déjà créée) : lieux (station, lieu du vaisseau), personnages dans leur lieu, vaisseau amarré à la station et constituant son lieu, journal, robot. Cinq faits de création, noms provisoires retenus, figés au codage. Tous : genre `world`, émis par le moteur du monde, avec `reason` (motif nommé, registre en données).

**Identifiants.** Le moteur attribue les identifiants avant d'émettre le fait (blocs de la région, `specs/noyau/entites.md`, Q8) ; le fait les porte tous : il nomme ce qu'il crée par ces identifiants, le rejeu n'en dérive aucun.

| Fait | Champ | Association du MCD réalisée |
| --- | --- | --- |
| `place.creation.completed` | `place` | identifiant du lieu créé |
| | `enclosing_place` (facultatif) | CONTENIR_LIEU (0,1) |
| `character.creation.completed` | `character` | identifiant du personnage créé |
| | `place` | SE_TROUVER_PERSONNAGE (1,1) |
| `vessel.registration.completed` | `vessel` | identifiant du vaisseau créé |
| | `owner` (personnage ou organisation) | POSSÉDER_PAR_PERSONNAGE ou POSSÉDER_PAR_ORGANISATION (MCD-7) |
| | `vessel_type` | ÊTRE_DE_TYPE (1,1) |
| | `place` (lieu existant, cité ; modifié par `2026-11-22-le-vaisseau-cite-son-lieu.md`) | CONSTITUER_LIEU (vaisseau 1,1 ; lieu 0,1) |
| | `moored_at` (lieu de l'amarrage initial) | AMARRER : amarré ou en vol, exactement l'un des deux (MCD-8) ; sans segment de trajectoire à la création |
| | `permanent_identity`, `name`, `flag` | attributs de VAISSEAU |
| | `systems` : liste de `{system, category, components}` | COMPRENDRE_SYSTÈME (1,N côté vaisseau, 1,1 côté système) |
| | `components` : liste de `{component, state}` dans chaque système | INTÉGRER_COMPOSANT (MCD-10) |
| `logbook.creation.completed` | `logbook` | identifiant du journal créé |
| | `rights_holder` | DÉTENIR_DROITS (1,1) (MCD-22) |
| | `original_vessel` | PLACER_ORIGINAL (1,1) (MCD-23) |
| `robot.creation.completed` | `robot` | identifiant du robot créé |
| | `logbook` | SERVIR_JOURNAL (1,1) ; date de synchronisation initiale = tick de création (pas de champ) |
| | `place` | SE_TROUVER_ROBOT (1,1) (MCD-18) |
| | `interface_port`, `interface_type` | ÉQUIPER_ROBOT (1,1) : le fait crée la prise d'interface (MCD-14) |

Le vaisseau est créé, citant son lieu, avec ses systèmes et composants, instanciés depuis le type de vaisseau en données. Le validateur vérifie que `systems` et `components` correspondent au type (catégories, nombre) ; l'état initial de chaque composant est celui du type, porté par le fait (le rejeu d'une région seule le reconstruit : option C-a de `entites.md`, Q6 (4), pour ces composants). Les attributs de LIEU et de PERSONNAGE (établissement, quartier, archétype ; statut, état) sont portés par leur fait de création ; leurs noms sont fixés au codage.

## Conséquences

- Les faits `logbook.rights.transferred` (existant) et un futur fait de déplacement de l'original restent des faits de changement.
- Les faits `logbook.rights.granted` et `logbook.original.placed` du tableau de `2026-11-22-rattachements-tranche-verticale.md` ne sont plus des faits de création : leurs liens sont portés par le fait de création du journal. Ils ne seraient nécessaires que pour un changement, que rien ne prévoit.
- Les noms et charges utiles des trois faits de création de la tranche sont proposés dans le compte rendu de JF du 2026-11-22, puis figés au codage.
- Nouvelle exigence MCD-26 dans `specs/noyau/mcd-tranche-verticale.md` : tout fait de création porte ses liens (1,1) ; sans l'un d'eux, il est rejeté.
