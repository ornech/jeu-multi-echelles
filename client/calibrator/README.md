# Visualiseur autonome J5.4

Le visualiseur est une scène Godot indépendante du cockpit et des MFD. Il lance
`navigation_calibrator --interactive` et échange des requêtes JSONL avec le noyau Rust.

## Lancement

Depuis le worktree J5.4 :

```bash
cargo build -p navigation_calibrator
godot --path client --scene res://calibrator/calibrator.tscn
```

Le processus Rust reste local, ne se connecte pas au serveur et ne lit pas la partie persistante.
Le bouton `RECALCULER` envoie une nouvelle requête sans recompilation ni redémarrage du
visualiseur. Une réponse qui ne correspond plus à l'identifiant de la requête courante est ignorée.

## Première calibration comparative

1. Renseigner l'origine et la destination.
2. Modifier le contournement, le freinage, la distance finale, la vitesse d'entrée et la poussée tenue.
3. Cliquer sur `RECALCULER`.
4. Cliquer sur `CONSERVER LA RÉFÉRENCE`.
5. Modifier un seul paramètre puis recalculer.
6. Utiliser la chronologie, les vues `global`, `exterior`, `cockpit` et `approach`.
7. Comparer les trajectoires et les graphiques synchronisés.

La scène centrale affiche la maquette du vaisseau sur la trajectoire. Dans cette vue, la
molette zoome, le bouton central de la souris déplace la carte et la touche `R` réinitialise
le centrage. Les séparateurs entre les colonnes peuvent être déplacés.

Le bouton `Capture` ouvre un fichier `capture.json` J5.1 et bascule la chronologie sur ce vol.
Un recalcul revient aux trajectoires du noyau.

La vue `COCKPIT` réutilise le pare-brise 3D du jeu, sans HUD. En rejeu, la caméra reprend le
quaternion et les positions apparentes des astres enregistrés. Pour un recalcul, la caméra suit
une estimation issue de la vitesse et des fonctions de cadrage du pare-brise. La rotation des
astres utilise le catalogue. La latitude, l'éclairage exact et les installations ne sont pas
reconstitués intégralement par les captures historiques.

Les boutons `Quai départ` et `Quai arrivée` ouvrent le plan tangent au sol. Le rectangle
de 5 000 × 5 000 m et le cercle de 86,6 m reprennent l'emprise du décor existant et son
anneau de quai. La trajectoire est projetée dans ce plan, avec correction de la rotation
du corps. Le bouton `Coupe` montre le site de profil, où les emprises au sol apparaissent
de chant. Les coordonnées latérales du vol ne sont pas disponibles dans le noyau 2D.

Les quatre graphiques ont une double graduation temporelle. Le bouton ↗ agrandit un graphique.
Le tangage et le roulis utilisent l'orientation de la caméra dans le repère de l'horizon local,
commune au cockpit, aux cadrans et aux courbes. Le roulis et le cap sont indéterminés à moins
d'un degré de la verticale, où l'horizon ne fournit plus une référence stable. Les courbes
interrompent alors le tracé. L'attitude calculée reste une estimation visuelle.
Molette : zoom, Ctrl + molette : horizontal, Maj + molette : vertical, bouton central : déplacement,
clic : position du curseur de vol. Le séparateur horizontal règle la hauteur des graphiques.
Au survol, les valeurs des échantillons les plus proches sont affichées.

Dans un worktree sans les textures locales du jeu, rendre le dossier `data/textures` disponible
depuis l'installation principale pour voir les cartes des astres.

## Conventions

- `Noyau` : trajectoire recalculée par Rust.
- `Capture` : données réellement enregistrées par Godot.
- Les orientations capturées sont visuelles.
- L'orientation dérivée de la vitesse est un indicateur graphique uniquement.
- L'attitude physique et la validation d'un départ en marche arrière restent indisponibles.
- Le facteur temporel ×24 n'est pas modifié par l'outil ; seule la vitesse de lecture est réglable.

## Tests ciblés

```bash
godot --headless --path client --script res://tests/calibrator_check.gd
godot --headless --path client --script res://tests/calibrator_layout_check.gd
cargo check -p navigation_calibrator
```
