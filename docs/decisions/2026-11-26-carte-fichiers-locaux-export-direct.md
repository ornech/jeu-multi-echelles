# Décision : carte alimentée par des fichiers locaux, planètes et satellites tirés de SPICE

- **Date** : 2026-11-26
- **Statut** : acceptée, modifiée par 2026-11-26-carte-tous-les-satellites.md (JF, 2026-11-28)
- **Origine** : choix de JF du 2026-11-26 (D1 à D3) ; détails rédigés par Claude (D4 et D5), acceptés par JF le 2026-11-26
- **Modifie** : `2026-11-26-donnees-astronomiques-de-reference.md` (§2, §3, §4) ; `2026-11-26-stockage-des-donnees-astronomiques.md` (points 1 et 3) ; `2026-11-26-carte-3d-et-priorites.md` (D1, point 3 ; D2, lot 1). Le reste est inchangé.
- **Remplace** : `2026-11-26-orbites-horizons.md` (proposée, jamais acceptée)
- **Raison du changement** : voir la carte au plus vite et au moindre coût.

## Décision

### D1. Planètes et satellites (choix de JF)

Orbites, rayons et rotations du Soleil, des planètes et des trois satellites viennent des noyaux SPICE publiés par le NAIF [@naifgenerickernels] : `de440s.bsp`, `mar099s.bsp`, `pck00011.tpc`. Les paramètres gravitationnels nécessaires aux éléments orbitaux sont lus dans les commentaires des deux fichiers `.bsp`. Les astéroïdes restent tirés de la base des petits corps [@jplsbdbqueryapi].

### D2. Albédo (choix de JF)

L'albédo des planètes est absent. Celui des satellites, que ces fichiers ne fournissent pas à l'outil, l'est aussi. Celui des astéroïdes est conservé.

### D3. PostgreSQL après la carte (choix de JF)

La carte lit un export JSON produit directement à partir des fichiers. Les tables PostgreSQL sont reportées après la carte.

### D4. Copie datée (proposition de Claude)

La source de vérité reste une copie datée en fichiers : les quatre fichiers téléchargés, conservés hors du dépôt. Un fichier d'entrée suivi par git fixe pour chacun son empreinte SHA-256 et sa date de consultation ; l'outil refuse un fichier différent. L'export n'est pas ajouté au dépôt (licence : point toujours ouvert).

### D5. Orbites exportées (proposition de Claude)

1. Éléments osculateurs à une date choisie à l'export, 00:00 TDB, calculés à partir des positions et vitesses des fichiers ; statut RÉEL.
2. Plan : écliptique J2000, obtenu par rotation du repère des fichiers d'une obliquité de 84381,448 secondes d'arc, statut DÉCISION DE CONCEPTION, sans source (choix de JF du 2026-11-26).
3. Unité astronomique : 149597870700 m [@jplastropar].

| Simplification provisoire | Phénomène qui la remplacera |
| --- | --- |
| `two_body_propagation` : à une autre date que son époque, la position vient d'une orbite à deux corps ; fidélité décroissante avec l'écart, vite pour la Lune | éphémérides précises |
| `planet_at_system_barycentre` : la Terre et les planètes de Mars à Neptune suivent l'orbite du barycentre de leur système | position de la planète autour du barycentre |

## Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| aucune requête, aucune saisie à la main, aucune base à installer | requêtes de sélection reportées |
| une seule forme d'orbite pour tous les corps | l'affichage perd la précision des fichiers loin de la date d'export |
| rayons et rotations lus dans les fichiers | `mar099s.bsp` ne couvre que 1995 à 2050 |

## Conséquences

- Aucun code n'est écrit par cette décision.
- La spécification `specs/noyau/import-astronomique.md` suit cette décision.
