# Décision : la préhistoire démarre sans graine, sur le monde de référence

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Origine** : demande de JF du 2026-11-28 (« mettre en route tout de suite la préhistoire », sans monde séparé), puis son accord sur le démarrage sans graine et sur l'ordre des deux briques ; rédaction de Claude ; acceptée par JF le 2026-11-28 (question fermée)
- **Modifie** : `2026-11-23-mecanisme-graines.md`, section « Préhistoire » (départ « à partir d'une ou plusieurs graines »)
- **Gel** : lève, dans les limites ci-dessous, l'étape « préhistoire » du dégel (`2026-11-25-franchissement-porte-g1.md`, section 7)

## Contexte

La vie autonome du monde est la première chose que le joueur doit éprouver. Le moteur fait déjà vivre le monde de référence (marché, population, vols), mais rien ne le montre. Les graines ne sont pas codées.

## Décision

1. La préhistoire démarre maintenant : le moteur avance le monde de référence sans joueur, à partir du temps du monde 0 (`2026-11-27-positions-au-temps-zero.md`).
2. Elle démarre **sans graine**. Les graines la rejoindront quand elles seront codées ; leur décision reste inchangée pour le reste.
3. Un seul monde : aucun monde de démonstration séparé, aucun script qui simule ce que le moteur ne fait pas.
4. Chaque lancement repart du temps 0. Avec les mêmes données, les mêmes règles et la même racine de hasard, l'histoire est la même.
5. Conserver une histoire pour la partie réelle sera décidé par JF le moment venu, avec son format d'enregistrement.
6. Deux briques, dans l'ordre :
   1. un lanceur qui écrit l'histoire du monde, et la carte qui la rejoue ;
   2. le Comptoir de Stickney, la Navette et le service de ravitaillement (`2026-11-28-choix-du-transport.md`), dans ce même monde.

## Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| le monde se voit vivre avant que les graines existent | sans graine ni transport, il évolue peu : sur 10 ans, mesurés le 2026-11-28, aucune pénurie ni aucun départ d'habitants |
| rien à enregistrer : le même lancement redonne la même histoire | une règle ou une donnée changée donne une autre histoire |
| un seul monde à entretenir | une histoire conservée plus tard dépendra du code qui l'a produite, et portera les simplifications provisoires du moment |

## Conséquences

- La carte continue de lire des fichiers, sans connexion au serveur (`2026-11-26-carte-3d-et-priorites.md`, D1).
- La persistance du FactLog n'est pas exigée par ces deux briques.
- Aucun code n'est écrit par cette décision : chaque brique a sa spécification.
