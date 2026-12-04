# Décision : navigation vers les stations et les astres, sans traverser les astres

- **Date** : 2026-12-04
- **Statut** : proposée
- **Modifie** : `2026-11-28-trajectoire-a-bascule-libre.md` (conséquence 1 : le trajet ne traverse plus un astre) ; `2026-12-03-bases-au-sol-points-ouverts.md` (proposée ; ordre : la chaîne passe avant la brique perception) ; `docs/feuille-de-route.md` (étape « Le monde vivant, vu par le joueur »)
- **Concerne** : `2026-11-30-bases-au-sol-3d-et-textures.md` ; `2026-12-03-positions-de-la-genese.md` (établissements au centre de leur astre) ; `specs/noyau/etats-marines-et-attitudes-de-depart.md` (positions nominales) ; `2026-12-03-lieux-et-classes-du-depart.md` (§5, habitats) ; `specs/noyau/ordre-de-depart.md`
- **Origine** : demande de JF du 2026-12-04 (collision avec les planètes, trajectoire vers le centre des astres, arrêt à distance ou mise en orbite, contournement au départ, trajectoire affichée avant validation, vol interplanétaire, position de toutes les stations connue du vaisseau) ; réponses de JF aux questions fermées du même jour ; rédaction de Claude

## 1. Choix de JF

| Point | Choix |
| --- | --- |
| ordre | maintenant, avant la brique perception (dérogation à la feuille de route) |
| modèle de vol | poussée sans gravité, comme aujourd'hui ; le trajet contourne les astres par des points de passage ; mise en orbite : arrivée sur l'orbite choisie, à la vitesse orbitale, puis le vaisseau suit cette orbite circulaire |
| orbites autour du Soleil | cercles dans le plan commun pour les 9 astres du monde (rayon et mouvement moyens réels) ; orbites képlériennes avec le module des objets enregistrés par le joueur |
| destinations de PLAN | toutes les stations, avec leur position, et tous les astres ; station à dock : amarrage, arrêt à une distance choisie ou orbite ; autre station ou astre : arrêt ou orbite |
| stations lunaires | 1, 3 et 5 autour de Terre–Lune L1 ; 2 et 4 autour de L2 ; le décalage de 100 km hors du plan est ignoré (simplification provisoire) |
| habitats de la ceinture | orbite synchrone de leur astre, au-dessus de la longitude 0° |
| affichage | PLAN prépare le vol et montre la trajectoire avant validation ; NAV allégée, consacrée au suivi de la trajectoire |

Demande de JF reportée : le joueur enregistrera un objet découvert, avec sa trajectoire, pour y revenir.

## 2. Modules, une spécification chacun, dans l'ordre

1. Orbites autour du Soleil et positions des stations dans le plan commun (rotation des astres pour les orbites synchrones, points de Lagrange, bases au sol à leur longitude).
2. Trajectoire : modes d'arrivée, état « en orbite », évitement des astres à l'arrivée comme au départ, vol entre deux systèmes.
3. Page PLAN de préparation, tracé de la trajectoire avant l'ordre, NAV allégée.
4. Plus tard : objets enregistrés par le joueur et orbites képlériennes.

## 3. Conséquences

1. Le noyau calcule toujours sans gravité ; près d'un astre et à faible poussée, le trajet n'est pas physique. Simplification provisoire, remplacée par l'intégration de la gravité.
2. Les scénarios validés dont les distances et les ticks changent sont recalculés et soumis à JF, scénario par scénario.
3. Les valeurs des positions restent des CHOIX FICTIFS validés par JF ; les rayons, masses et rotations sont RÉELS (données astronomiques de référence).

Aucun code n'est écrit par cette décision.
