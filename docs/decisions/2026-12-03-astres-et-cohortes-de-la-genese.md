# Décision : astres de la genèse, orbite de la Lune et cohortes différées

- **Date** : 2026-12-03
- **Statut** : acceptée (JF, 2026-12-03, réponses à des questions fermées : « Pas de cohorte pour l'instant », « Sourcées, comme Phobos », « Tolérance selon l'excentricité »)
- **Modifie** : `specs/noyau/genese-du-monde-de-depart.md` (section 3 : effectifs agrégés, premier palier) ; `specs/noyau/positions-orbitales.md` (PO-T11, PO-T13, plan commun du système terrestre)
- **Concerne** : `2026-12-03-positions-de-la-genese.md` ; `data/catalogue/corps.json` ; `data/monde-depart/lieux.toml`

## 1. Raison

Les 50 établissements du départ sont rattachés à la Terre, à la Lune, à Mars, à Phobos, à Déimos, à Cérès, à Vesta, à Pallas et à Hygie ; le catalogue ne connaissait que les trois derniers astres martiens. Les cohortes exigent une catégorie sociale, et seules existent celles du monde de référence.

## 2. Décision

1. **Astres.** Le catalogue reçoit la Terre, Cérès, Vesta, Pallas et Hygie comme astres centraux, sans orbite, et la Lune en orbite autour de la Terre. Statut **RÉEL** ; sources : noyaux génériques NAIF pour la Terre et la Lune (comme Phobos et Déimos), base SBDB du JPL pour les quatre astéroïdes.
2. **Orbite de la Lune.** Ses trois valeurs sont calculées par `tools/build_orbits.py` depuis l'export astronomique, à la même date que Mars. Le plan commun du système terrestre est celui de l'orbite de la Lune, son seul satellite (choix de méthode, sans effet sur Mars).
3. **Tolérance de PO-T13.** L'écart au tick 0 entre le cercle et l'ellipse est inférieur à 2 % du rayon, ou à deux fois l'excentricité fois ce rayon si c'est plus (Lune : excentricité ≈ 0,055, écart ≈ 6,8 %). La simplification `circular_orbit` reste provisoire.
4. **Cohortes différées.** Le premier palier de la genèse importe les lieux, les organisations, les vaisseaux et les équipages, sans cohorte. Les effectifs agrégés et leurs catégories viennent dans un incrément suivant ; jusque-là, le scénario GE-T03 (300 000 habitants comptés) reste en `@wip`.

Statut : **DÉCISION DE CONCEPTION** pour les points 2 à 4.

## 3. Conséquences

- La Terre et la Lune partagent un repère ; Mars, Phobos et Déimos un autre ; chaque astéroïde le sien. Un vol entre deux repères reste hors du modèle actuel.
- Les identifiants des astres sont ceux de l'export : `earth`, `moon`, `ceres`, `vesta`, `pallas`, `hygiea`.
