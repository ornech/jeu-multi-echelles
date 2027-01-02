# Visualiseur autonome J5.4

Le visualiseur est une scène Godot indépendante du cockpit et des MFD. Il lance
`navigation_calibrator --interactive` et échange des requêtes JSONL avec le noyau Rust.

## Essai J6.1 : navigation locale 3D

Depuis `/data/projets/jeu-multi-echelles/.worktrees/j5-telemetry` :

```bash
cargo build -p navigation_calibrator
godot --path client --scene res://calibrator/calibrator.tscn
```

Choisir `Base de Baïkonour` puis `Base de Kourou` ou `Base de Malindi`, ou
`Colonie de Shackleton` puis `Colonie de Malapert` (même longitude, latitudes
distinctes). Cocher **3D LOCALE · comparer XY / XYZ** juste au-dessus de
**RECALCULER** : le changement de mode déclenche directement le calcul. Le
sélecteur **Trajectoire affichée** permet de choisir la route expérimentale
`· 3D locale` ou les routes 2D disponibles. L'onglet **TRAJ.** projette les
coordonnées XYZ de la route 3D sur le pôle du corps ; les routes 2D restent
signalées comme équatoriales. L'onglet **COCKPIT** utilise les coordonnées 3D,
le shader de sol du jeu et la seule rotation astronomique du globe. La
chronologie et le bouton de lecture utilisent le facteur courant ×1. Le
sélecteur de vitesse ne change que la vitesse de lecture.

Le calcul 3D est disponible uniquement dans le binaire du calibrateur, via
l'option Rust `local-3d-experiment`. Il reprend la durée, la poussée et le
contournement d'un hop 2D calculé sur une séparation angulaire équivalente,
puis construit les positions, vitesses et accélérations XYZ dans le plan du
grand cercle des sites réels. Il ne planifie pas encore de virage latéral
indépendant ni de poursuite d'un quai mobile en 3D. La caméra est cadrée sur
l'horizon local quand le mouvement pointe trop haut ; ce cadrage n'oriente pas
le vaisseau. L'orientation du vaisseau affichée est **déduite de sa vitesse
relative au sol** ; aucune attitude physique autonome ou commande de roulis
3D n'existe dans le noyau. À vitesse quasi nulle (< 0,01 m/s), cette
orientation est indéterminée. Les routes 2D et 3D n'ont pas la même position
physique de départ lorsque la latitude est non nulle : leur comparaison est
une comparaison de modèles, pas un rejeu du même état physique.

Les coordonnées XYZ sont **inertielles centrées sur le corps**, et non des
coordonnées barycentriques du système. La translation du corps est retirée du
profil 2D avant le calcul local. Les raccordements mesurés dans les trois cas
présentent moins de 1,3 mm de saut de position et moins de 0,003 m/s de saut
de vitesse ; l'accélération reste discontinue aux changements de poussée du
profil historique (jusqu'à 9,55 m/s² de saut). L'altitude lunaire minimale
brute est −0,000311 m à l'instant initial : elle découle de l'arrondi au
millimètre du point de départ dans le segment et dépasse la tolérance J3 de
−1 nm. Elle reste signalée ; aucune correction ou collision n'est déduite
de sa seule valeur. Le modèle expérimental n'a pas encore de contrôle de
collision continu entre les échantillons, ni de roulis physique commandable.

Test ciblé :

```bash
cargo test -p navigation_calibrator local_3d_tests::three_ground_routes_use_catalogue_latitude_and_kernel_segments
godot --headless --path client --script res://tests/calibrator_local_3d.gd
```

## Lancement

### Essai J6.3 — XYZ natif (surface → surface)

Depuis `.worktrees/j5-telemetry` :

```bash
cargo build -p navigation_calibrator
godot --path client --scene res://calibrator/calibrator.tscn
```

Choisir `Base de Baïkonour` → `Base de Kourou`, activer **3D LOCALE**, puis
`RECALCULER`. Dans **TRAJECTOIRE AFFICHÉE**, comparer `historical-default`
(XY), `3D locale` (projection de segments XY), `XYZ native directe` et
`XYZ native point de passage`. Le champ **Point hors plan (°)** modifie la
déviation latérale du dernier essai et recalcule sans redémarrage. `0°`
supprime le détour. Refaire l'essai avec `Colonie de Shackleton` →
`Colonie de Malapert`. Les vues `TRAJ.` et `COCKPIT` partagent la chronologie ;
le cadre « Écart physique au plan initial » mesure la non-planarité en km.

L'export HUD existant (`user://calibrator_hud/`) contient les vecteurs
physiques XYZ, la direction de poussée, le cap sol et l'accélération latérale,
ainsi que les quaternions visuels séparés. Le noyau calcule la trajectoire
en XYZ à partir des deux sites réels, du rayon et de la rotation du corps ;
ce mode ne lit ni ne modifie le monde persistant. L'attitude affichée est un
**guidage visuel déduit** de la vitesse sol et de l'accélération latérale,
limité en vitesse angulaire. Ce n'est pas une dynamique rotationnelle physique.

Tests ciblés :

```bash
cargo test -p kernel --lib --features local-3d-experiment native_3d::tests
cargo test -p navigation_calibrator native_xyz_catalogue_routes_turn_and_detour_physically -- --nocapture
godot --headless --path client --script res://tests/calibrator_local_3d.gd
```

Le détour est défini par un décalage angulaire du point de passage. La
géométrie directe reste naturellement proche du plan du grand cercle. Les
trajectoires et l'attitude expérimentales ne sont pas intégrées au jeu.
Dans ce prototype, les champs de freinage et de finale continuent à régler
les deux représentations historiques, mais pas le calcul XYZ natif ; seuls
le contournement, le dégagement, la poussée tenue et l'écart hors plan y
sont appliqués. La vitesse angulaire visuelle suit la limite de caméra
existante ; les angles d'Euler près d'une visée verticale restent ambigus.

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

## Première boucle de correction du départ

Choisir `Base de Baïkonour` puis `Base de Kourou`. Le recalcul conserve la trajectoire
`historical-default` à côté de la trajectoire expérimentale. Le profil de production reste
intact. Dans `DÉPART EXPÉRIMENTAL`, la hauteur et la durée de montée ainsi que la durée de
sustentation modifient les **segments physiques du noyau**. Le début d'orientation, la cible de
visée rapportée à la verticale locale ou son écart à la règle existante, le sens de rotation
dans le plan, la fin du mode de rotation de départ, la limite de vitesse angulaire, son accélération et
la cible de roulis modifient uniquement le rejeu de `Windshield._steer`. Un réglage de cap
initial est appliqué aux deux trajets comparés pour conserver des conditions identiques.

Pour examiner une condition initiale mesurée à l'arrivée de la capture
`flight_2263440000_2418646732`, entrer `108,37°` dans `Cap initial / verticale locale` :
la case `Utiliser le cap initial saisi` s'active automatiquement. La décocher pour revenir
au cap initial du quai. Cette valeur est exprimée par rapport à la
verticale du quai. Un essai **non validé pour le jeu** emploie une montée à `12 m` en `60 s`
simulées, une sustentation de `240 s` simulées, un début d'orientation à `60 s` simulées et une
fin de mode rotation départ à `12 s` réelles. Au début de la translation, le roulis et la visée
sont alors alignés dans le rejeu ; une composante arrière subsiste pendant le dégagement.
Cliquer sur `RECALCULER`, sélectionner un bloc `VISÉE` ou une transition de roulis dans
`Pilotage`, puis comparer les deux profils avec le sélecteur `Trajectoire analysée`. Les
commandes de lecture, les vues et les graphiques utilisent le même curseur. Modifier ensuite
une seule consigne et recalculer : aucun redémarrage n'est nécessaire.

Le bilan `Marche arrière rejouée` compare la vitesse **relative au sol** et le vecteur avant
visuel pendant la montée initiale, jusqu'à `10 km` d'altitude. Il distingue le temps réel,
la distance reculée, la vitesse arrière maximale et le minimum signé brut. Le seuil de
mesure `−0,001 m/s` correspond à la résolution de la vitesse exportée par le noyau ; il
ne constitue pas une tolérance comportementale. Toute valeur négative doit être examinée.
Avec un cap initial de `108,37°`, une montée verticale commence avec une composante
longitudinale arrière : la sustentation ultérieure ne peut pas effacer ce début. L'essai
permet de constater ce conflit, sans imposer une rotation au quai dont la compatibilité avec
les attaches reste à établir. Le modèle visuel du Polo s'étend à environ `9,5 m` du centre ;
`12 m` est un essai d'enveloppe, pas une hauteur de sécurité validée pour le quai.

Les captures historiques restent consultables via `Capture`, notamment
`~/.local/share/godot/app_userdata/client/navigation_captures/flight_1252380000_21679243/capture.json`.
Cette capture commence après le dégagement : elle ne fournit pas le cap au moment exact de
l'ordre de départ. Le rejeu part d'un état initial explicite et ne reproduit donc pas tous
les écarts de l'ancien vol. Les corrections restent en mémoire et ne sont jamais injectées
dans une partie persistante.

## Séquenceur de décisions J5.4 bis.3

L'onglet `Séquenceur` partage son curseur avec les vues du vol, les cadrans et les graphiques.
Clic : chercher l'instant ou inspecter un marqueur ; molette : zoom temporel ; Maj + molette :
défilement des pistes ; bouton central : déplacement temporel. La barre verticale à droite
donne accès à toutes les pistes. `↗ Agrandir` ouvre le séquenceur sur tout l'écran, en conservant
le zoom et le défilement à la fermeture. Les boutons `Décision` passent au prochain changement
de construction, de règle ou de cible. Le séparateur horizontal règle la hauteur du séquenceur.
L'onglet `Graphiques` conserve les courbes précédentes sans recouvrir les paramètres.

Le panneau droit sépare `Cadrans`, `Mesures` et `Décision`. Un clic sur un marqueur ouvre
l'inspecteur de décision et replace la maquette au même instant. `↗ Agrandir` dans `Cadrans`
affiche les trois cadrans à grande taille. L'inspecteur indique l'origine, la condition,
la cible, le sens et le taux appliqué lorsqu'ils figurent dans la capture ; une valeur absente
reste explicitement indisponible. Les étapes physiques du noyau ne sont plus présentées comme
des ordres de pilotage. Une capture ancienne sans `route_decisions` ne permet pas de retrouver
rétrospectivement la branche exacte de construction du noyau.

L'onglet `Pilotage` est la lecture fonctionnelle : blocs de phases analytiques, blocs de
manœuvres déclenchés par une consigne enregistrée, et courbes cibles graduées. Le bloc de
retournement commence au changement de cible ; il s'arrête au premier roulis visuel mesuré
à 1° de la cible, ou à la prochaine consigne. Cette borne mesurée ne change pas la physique.
Le panneau `Décision` répond aux questions quand, pourquoi, sens, amplitude, vitesse et
attitude cible. `Trace brute` et `Pistes techniques` conservent les détails techniques et le
JSON. Le séquenceur agrandi garde une prévisualisation du vol et la fiche de décision.
Dans `Pistes techniques`, le bouton `↗ Agrandir les pistes` ouvre la même prévisualisation
avec des pistes plus hautes et des libellés de 17 pixels ; la barre verticale permet de
parcourir toutes les mesures. Les valeurs haute et basse de chaque courbe sont affichées
dans la marge de sa piste.
Un recalcul affiche explicitement « pilotage Godot rejoué » : les fonctions de visée et de
rotation du jeu sont exécutées sur la route du noyau, mais ce rejeu n'est pas une capture du jeu.
Les rôles détaillés des segments
physiques restent inconnus lorsque la capture ne transmet pas leur décision de construction.

Les pistes de segments proviennent du noyau ; les cibles de roulis et les décisions de nez,
d'horizon et de direction proviennent de Godot. Les quaternions visuels du vaisseau et leurs
cibles sont distincts du quaternion de caméra. Sur un recalcul, l'orientation reste une
estimation Godot issue de la vitesse et n'atteste aucune attitude physique indépendante.
Une vitesse longitudinale négative est une observation contextualisée par la phase et le
référentiel enregistré. Elle n'est signalée comme départ en marche arrière que si la capture
la classe `reverse` pendant `departure_clearance` ; l'absence de signalement ne prouve pas
la conformité d'un vol sans données suffisantes.
Le taux et l'accélération angulaires visuels sont dérivés de l'écart entre quaternions successifs :
une rupture d'Euler seule n'est pas considérée comme une rotation. Les pistes `Attitude attendue`
et `Corrections` sont vides en attendant un jalon autorisé.

Pour joindre la branche de construction de la route à **un vol local nouveau**, compiler les
deux programmes du même worktree, puis démarrer une partie locale avec le diagnostic explicite :

```bash
cd /data/projets/jeu-multi-echelles/.worktrees/j5-telemetry
cargo build -p server -p navigation_calibrator
SILLAGE_NAV_ROUTE_DECISIONS=1 target/debug/server run --local
SILLAGE_NAV_CAPTURE=1 godot --path client
```

`SILLAGE_NAV_ROUTE_DECISIONS` est désactivé par défaut et refusé hors du mode local. Le champ
réseau facultatif `flight.route_decisions` est omis quand le diagnostic est inactif. Il n'est
publié que si le recalcul reproduit exactement tous les segments physiques du vol actif.
Il est figé dans `metadata.json` au départ par la capture J5.1. Une capture antérieure
reste consultable ; l'absence de branche historique est indiquée comme indisponible.
L'extension facultative demande un serveur et un client reconstruits ensemble.

Pour enregistrer les décisions visuelles pendant un vol réel, lancer Godot avec
`SILLAGE_NAV_CAPTURE=1 godot --path client`. Les fichiers sont annoncés dans la console et
créés sous `~/.local/share/godot/app_userdata/client/navigation_captures/<run_id>/`.
Le bouton `Décisions à cet instant` lit `pilot_decisions` au curseur de la capture :
`Nose.of`, cadrage de l'horizon et interpolation de `Windshield._steer`.
Cette instrumentation utilise le commutateur de capture existant, désactivé par défaut.
Les captures antérieures restent importables, sans décisions rétrospectives inventées.

Capture de référence pour l'étude du futur séquenceur J5.4 bis.3 :
`flight_1217340000_3920735165` (Kourou → Baïkonour, 29 décembre 2026). À l'échantillon
2802, 52,978203 s après le début de la capture, la cible de roulis passe de 0° à 180°.
Le critère `Windshield.level` devient positif hors de la bande morte : produit vectoriel
50,1387 contre un seuil de 49,9987 dans les unités de la scène, soit 0,050140 contre 0,05
après division par la norme de la direction du corps. Les anciennes captures ne portent
que `significant_change` du mouvement image par image ; les nouvelles distinguent
`roll_target_changed` et `motion_significant` et conservent le motif exact dans
`roll_target_decision`. Le bouton `Changement de cible de roulis suivant` retrouve aussi
la transition dans une ancienne capture en comparant deux cibles consécutives, même si
`significant_change` y vaut `false`. Cette capture originale doit être conservée telle quelle.

La vue `COCKPIT` réutilise le pare-brise 3D du jeu, avec un HUD NAV/RADAR de diagnostic propre au calibrateur. En rejeu d'une capture, la caméra reprend le
quaternion et les positions apparentes des astres enregistrés. Pour un recalcul, la caméra suit
les règles Godot de visée et de rotation, avec un état initial explicite. La rotation des
astres utilise le catalogue. La latitude, l'éclairage exact et les installations ne sont pas
reconstitués intégralement par les captures historiques.

### J6.2 — HUD NAV/RADAR expérimental

Dans `COCKPIT`, le réticule indique l'axe visuel du vaisseau, le cercle la direction de
la vitesse relative à la surface, les traits tangents le limbe géométrique visible du
corps, et le bandeau inférieur le cap géographique (000° nord, 090° est). Le cap et le
roulis sont masqués près de la verticale ; le vecteur de vol est masqué en dessous de
0,01 m/s ou hors champ. Les graduations de tangage positives sont continues, les
négatives discontinues. Le marqueur du corps suit son diamètre apparent et disparaît
quand il remplit la verrière. Une destination 3D hors champ reçoit un chevron.
Quand la destination coïncide avec le réticule, son symbole et son étiquette sont
décalés avec un trait de rappel vers la direction réellement projetée. La position
physique du contact et la trajectoire ne sont pas modifiées.
Les quatre coins d'encadrement sont réservés aux planètes et aux lunes ; une base
garde son triangle sur un trait, y compris lorsqu'elle est sélectionnée.

Dans le calcul local 3D, la caméra est solidaire de l'orientation **visuelle déduite de
la vitesse au sol**. Ce mode ne fournit toujours pas une attitude physique indépendante
du vaisseau : le réticule et le vecteur de vol coïncident souvent, et leur coïncidence
ne démontre pas l'absence de marche arrière. Les captures conservent leurs quaternions
visuels distincts pour le vaisseau et la caméra ; les contacts absents des captures ne
sont pas reconstitués. Le limbe est calculé avec la hauteur d'œil minimale du décor
proche (`eye_m`), et non en confondant le plan tangent local avec l'horizon visible.

Le bouton `Exporter trace HUD` écrit un JSON dans
`~/.local/share/godot/app_userdata/client/calibrator_hud/`, avec un enregistrement par
échantillon de trajectoire. Les positions, vitesses et accélérations du
noyau y restent séparées des quaternions visuels et de la vitesse sol reconstruite.
Le parcours d'export est effectué hors de la boucle de rendu. La commande de lancement
reste `cargo build -p navigation_calibrator && godot --path client --scene
res://calibrator/calibrator.tscn` depuis ce worktree ; choisir `3D LOCALE`, recalculer,
puis ouvrir `COCKPIT`.

Les boutons `Quai départ` et `Quai arrivée` ouvrent le plan tangent au sol. Le rectangle
de 5 000 × 5 000 m et le cercle de 86,6 m reprennent l'emprise du décor existant et son
anneau de quai. La trajectoire est projetée dans ce plan, avec correction de la rotation
du corps. Le bouton `Coupe` montre le site de profil, où les emprises au sol apparaissent
de chant. Les coordonnées latérales du vol ne sont pas disponibles dans le noyau 2D.

Les quatre graphiques ont une double graduation temporelle. Le bouton ↗ agrandit un graphique.
En rejeu d'une capture, la vue extérieure et ses cadrans utilisent le quaternion visuel du
vaisseau ; la vue cockpit et ses cadrans utilisent celui de la caméra. Le curseur temporel est
commun aux deux vues. Sur un recalcul XY, l'orientation reste une estimation de caméra,
et non une attitude du noyau. Sur le prototype XYZ natif J1, les cadrans utilisent le quaternion
de guidage cinématique calculé par le noyau ; il n'intègre pas une dynamique de couple ou d'inertie.
Les courbes de tangage et de roulis du séquenceur
montrent l'orientation visuelle du vaisseau capturé. Le roulis et le cap sont indéterminés à moins
d'environ cinq degrés de la verticale, où l'horizon ne fournit plus une référence stable. Les courbes
interrompent alors le tracé. L'attitude rejouée reste une orientation visuelle, pas une attitude
physique indépendante du vaisseau.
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
- L'attitude physique de production reste indisponible. Le quaternion J1 est une consigne cinématique
  bornée du prototype local XYZ ; la vérification d'absence de marche arrière ne vaut que pour la
  phase de départ testée, pas pour un vol de production.
- Le calibrateur lit le facteur temporel du monde (×1). Une capture ancienne conserve le facteur enregistré dans ses métadonnées (souvent ×24). La vitesse de lecture reste indépendante.

## Tests ciblés

```bash
godot --headless --path client --script res://tests/calibrator_check.gd
godot --headless --path client --script res://tests/calibrator_layout_check.gd
cargo check -p navigation_calibrator
```

## Prototype J1 — Lot A

Lancer l'interface isolée (sans serveur de partie) :

```bash
cd /data/projets/jeu-multi-echelles/.worktrees/j5-telemetry
cargo build -p navigation_calibrator
/home/jf/sillage-paquet/sillage/godot --path client --scene res://calibrator/calibrator.tscn
```

Choisir un trajet surface–surface d'un même corps, activer `3D LOCALE`, laisser les valeurs
nominales du départ à 30 m / 11 s et 30°/s / 15°/s², puis cliquer `RECALCULER`. Dans
`TRAJECTOIRE AFFICHÉE`, sélectionner l'entrée `XYZ natif directe` du profil expérimental
(par défaut `15-150`). La vue `COCKPIT` présente la maquette orientée par le quaternion de
guidage du noyau. L'option `Utiliser le cap initial saisi` permet d'éprouver un autre écart,
notamment 90° ou 180° ; 0° signifie nord local. La référence XY historique reste sélectionnable
pour comparaison et n'est pas modifiée.

Ce prototype ne modifie pas les vols du jeu. L'enveloppe des équipements du quai, la masse et
la poussée réelle ne sont pas incluses : il vérifie le dégagement par rapport au corps, les
cinématiques configurées, la continuité et la direction de départ dans le modèle expérimental.
