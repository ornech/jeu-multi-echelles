# Décision : exception fictive de la pesanteur des stations

- **Date** : 2026-12-18
- **Statut** : acceptée (JF, 2026-12-18)
- **Concerne** : `CLAUDE.md` (« Portée du réalisme ») ; `2026-11-20-etablissements.md` (gravité d'une station : rotation ou microgravité par section) ; `specs/noyau/plans-des-lieux.md` (anneau, moyeu, ascenseur)
- **Origine** : demande de JF du 2026-12-18 (« supprime les contraintes physiques pour les stations et la notion d'anneau ») ; rédaction de Claude

## 1. Constat

Pour que la pesanteur de l'anneau soit plausible, le plan d'une station en orbite sépare un anneau tournant, qui porte les lieux, d'un moyeu sans pesanteur, qui porte les quais. Les deux ne sont reliés que par un ascenseur. Mesuré sur les 32 établissements en orbite, ce plan donne aux stations 73 % de surface de circulation, et jusqu'à 208 m (75 s de marche) entre un sas et un lieu. Cette contrainte physique dégrade l'expérience de jeu sans rien apporter à la décision du joueur.

## 2. Décision proposée

Tout établissement en orbite (capitale orbitale, station, relais, habitat) a dans tout son volume une pesanteur de 1 g, sans rotation, comme au sol. C'est une exception fictive à la physique. Elle s'arrête à ce qui suit :

- elle vaut à l'intérieur des établissements en orbite, pas dans les vaisseaux ni dans l'espace ;
- aucune machine n'est décrite, et rien ne s'en sert comme propulsion, comme arme ou comme source d'énergie ;
- elle ne change ni les orbites, ni les masses, ni les manœuvres d'accostage ;
- le plan d'une station suit donc la même recette qu'une base au sol, sans anneau, sans moyeu et sans ascenseur.

DÉCISION DE CONCEPTION ; elle n'est pas provisoire : aucun phénomène ne la remplacera.

## 3. Conséquences à l'acceptation

- Ajouter l'exception à la section « Portée du réalisme » de `CLAUDE.md` et à `docs/architecture.md`.
- Modifier par `/changer-decision` la phrase de `2026-11-20-etablissements.md` sur la gravité des stations.
- Réviser `specs/noyau/plans-des-lieux.md` (version du 2026-12-18) : l'anneau, le moyeu et l'ascenseur disparaissent, et les plans changent, donc l'état zéro du monde aussi.
