# Décision : positions des établissements à la genèse, rattachement à l'astre seul

- **Date** : 2026-12-03
- **Statut** : acceptée (JF, 2026-12-03, réponse à une question fermée : « Astre seul, lat/long plus tard »)
- **Concerne** : `2026-12-03-lieux-et-classes-du-depart.md` (points 10 et section 5 : longitudes des stations martiennes, latitudes et longitudes des colonies) ; `2026-11-30-bases-au-sol-3d-et-textures.md` (module « base en latitude et longitude et positions en 3D ») ; `specs/noyau/genese-du-monde-de-depart.md` ; `specs/noyau/positions-orbitales.md`

## 1. Raison

Les décisions du départ donnent des latitudes et des longitudes, mais le noyau place un lieu au centre de son astre, dans un plan commun. La base en latitude et longitude et les positions en 3D forment un module à part, avec sa spécification (`2026-11-30-bases-au-sol-3d-et-textures.md`, point 2), qui n'est pas encore écrit.

## 2. Décision

1. À la genèse, chaque établissement est rattaché à son astre, à sa position actuelle dans le noyau (centre de l'astre).
2. Les latitudes et les longitudes restent dans `2026-12-03-lieux-et-classes-du-depart.md` ; elles n'entrent ni dans les données de départ ni dans le MCD avant la spécification du module en 3D.
3. **Simplification provisoire** : elle sera remplacée par la position de la base en latitude et longitude, selon ce module.

Statut : **DÉCISION DE CONCEPTION**.

## 3. Conséquences

- Jusqu'au module en 3D, deux établissements d'un même astre sont au même point : un trajet entre eux a une durée nulle.
- Aucun scénario validé ne change.
