# Décision : l'immatriculation cite le lieu qu'elle constitue

- **Date** : 2026-11-22
- **Statut** : acceptée (JF, 2026-11-22)
- **Concerne** : `2026-11-22-faits-de-creation-complets.md` (tableau des faits de création, `vessel.registration.completed`, et ordre de création) ; `2026-11-22-rattachements-tranche-verticale.md` (point 5, tableau CONSTITUER_LIEU)
- **Origine** : décision de JF du 2026-11-22 (option 1), après constat d'une circularité : Alma doit se trouver dans le lieu de l'Aube, l'Aube doit avoir Alma pour propriétaire, et le lieu de l'Aube n'existait que par l'immatriculation.
- **Portée** : modifie `2026-11-22-faits-de-creation-complets.md`.

## Décision

1. Le lieu d'un vaisseau est un **lieu ordinaire**, créé par `place.creation.completed`. `vessel.registration.completed` ne crée plus de lieu : il **cite** un lieu existant par `place`, comme il cite son propriétaire et son type. « L'immatriculation crée le lieu » devient « l'immatriculation cite le lieu qu'elle constitue ».
2. Cardinalité CONSTITUER_LIEU : vaisseau (1,1), lieu (0,1). Le lieu cité est refusé s'il n'existe pas, ou s'il est déjà constitué par un autre vaisseau. Un lieu constitué par aucun vaisseau reste un lieu ordinaire.
3. L'immatriculation crée toujours le vaisseau, ses systèmes et ses composants.
4. Ordre de création : lieux, personnages (dans leur lieu), vaisseau (propriétaire, amarrage, lieu constitué), journal, robot.

## Conséquences

Le monde de référence crée B1 puis le lieu d'Aube ; Alma est créée dans le lieu d'Aube, Gabriel à B1 ; le vaisseau Aube cite Alma, B1 (amarrage) et son lieu. Les règles 1, 2 et 2 bis ne changent pas de texte : seule la définition de l'étape A change.
