# Décision : bases au sol en latitude et longitude, positions en 3D, astres texturés sur la carte

- **Date** : 2026-11-30
- **Statut** : acceptée
- **Concerne** : `specs/noyau/positions-orbitales.md` (plan commun, lieu au centre de son corps) ; `specs/noyau/colonie-et-navette.md` (colonie au centre de Mars) ; `specs/noyau/carte-affichage.md` (textures et rotation hors périmètre) ; `2026-11-26-carte-3d-et-priorites.md` (limites de la dérogation)
- **Origine** : demande de JF du 2026-11-30 (une base sur Mars avec latitude et longitude, approches en orbite puis descente sans percuter l'astre), accord sur la 3D, demande de textures et réponses à trois questions fermées ; rédaction de Claude

## 1. Choix de JF

| Point | Choix |
| --- | --- |
| géométrie du noyau | positions en 3D, pour qu'une base ait une latitude et une longitude |
| carte | astres texturés |
| astres avec carte réelle | planètes et grosses lunes : texture réaliste quand elle est disponible |
| autres astres | texture générique, suffisamment réaliste |
| stations et vaisseaux | pas de texture ; marqueurs inchangés |
| ordre | textures d'abord, noyau en 3D ensuite |

## 2. Portée

1. Premier module : `specs/noyau/carte-textures.md` (rotation des astres dans l'export, textures sur la carte). Il ne touche ni le noyau ni les données du monde.
2. Modules suivants, chacun avec sa spécification : base en latitude et longitude et positions en 3D ; évitement des astres ; orbite, descente et montée ; affichage de ces phases.
3. La carte reste un outil de développement (A15). Le premier module s'ajoute au lot 1 de la dérogation de `2026-11-26-carte-3d-et-priorites.md`, dont les autres limites sont inchangées.

## 3. Points ouverts

| Point | Bloque |
| --- | --- |
| qui se pose : les cargos, ou des navettes depuis l'orbite | orbite, descente et montée |
| propulsion à fusion près d'une base (jet destructeur) | orbite, descente et montée |
| scénarios validés dont les distances et les ticks changeront | base en latitude et longitude |
| place de ces modules dans la feuille de route, après les textures | base en latitude et longitude |

## 4. Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| la latitude a un effet réel sur les distances et les approches | positions, trajectoires, faits de vol et leurs schémas à étendre |
| la carte permettra de contrôler à l'œil la place d'une base | une texture n'est juste que si l'orientation de l'astre l'est |
| rendu plus lisible | fichiers d'images extérieurs au dépôt, avec crédits à afficher |

Aucun code n'est écrit par cette décision.
