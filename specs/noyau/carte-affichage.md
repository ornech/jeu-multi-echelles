# Composant : affichage de la carte 3D du système (outil de développement)

- Statut : validée par JF le 2026-11-26 ; écoulement du temps (§1, 2, 3.2 et CAR-T03) changé le 2026-11-28 à la demande de JF, qui remplace les boutons de pas fixes ; échelle et approche automatique (§3.4, 3.7, CAR-T13 et T14) ajoutées le même jour à sa demande, puis tailles réelles des astres (§3.3, CAR-T15) ; export au format 2, nouveaux types, orbites et fluidité (§3.1, 3.3 à 3.6, 3.8, CAR-T16 à T18) : validés par JF le 2026-11-28
- Date : 2026-11-26
- Porte visée : aucune (lot 1, travail anticipé sous dérogation)
- Complétée par : `specs/noyau/carte-tailles-reelles.md` (tailles réelles des vaisseaux et des stations) ; `specs/noyau/carte-textures.md` (rotation et textures des astres, export au format 4)
- Origine : `docs/decisions/2026-11-26-carte-3d-et-priorites.md`, `docs/decisions/2026-11-26-carte-fichiers-locaux-export-direct.md`, `docs/decisions/2026-11-28-complements-de-l-export-astronomique.md`, `docs/decisions/2026-11-28-cometes-et-pluton.md`, réponses de JF du 2026-11-26 (date, tailles, contenu, noms) et du 2026-11-28 (orbites des lunes, familles à l'ouverture, fluidité, noms des lunes, lune repère de l'approche)

## 1. Objet

Un projet Godot 4, distinct du client et du prototype, lit l'export de la carte (`specs/noyau/import-astronomique.md`, §3.6) et montre le système en 3D à une date réglable. C'est un outil de développement, jamais une surface de jeu.

Hors périmètre : stations et vaisseaux, connexion au serveur, base de données, noyau, marche arrière, rotation des corps à l'écran, formes réelles, textures.

Les corps réellement dessinés, selon le zoom, sont fixés par `specs/noyau/carte-paliers-de-detail.md`, qui l'emporte sur les §3.3 et 3.5.

## 2. Exigences couvertes

| Exigence | Critères |
| --- | --- |
| lecture de l'export ; refus d'un export inutilisable | CAR-T01 |
| date et heure ; lecture, pause, vitesse ; positions calculées ; écart à l'époque | CAR-T02, CAR-T03, CAR-T04 |
| tailles symboliques, tailles réelles de près | CAR-T05, CAR-T15 |
| navigation, centrage, orbites | CAR-T06, CAR-T07 |
| liste avec recherche, filtres | CAR-T08, CAR-T09 |
| fiche du corps | CAR-T10 |
| distances | CAR-T11 |
| noms et libellés en fichier de traduction | CAR-T12 |
| barre d'échelle, approche au clic | CAR-T13, CAR-T14 |
| orbites tracées d'office | CAR-T07, CAR-T16 |
| fluidité avec environ 1 600 corps | CAR-T17 |
| noms des corps venus de l'export | CAR-T18 |

## 3. Comportement

### 3.1 Lancement et chargement

Le projet est dans le dossier `tools/system_map`. Godot est fixé à la version 4.7.2.

```bash
godot --path tools/system_map -- --export "$PWD/data/astronomy/map_export.json"
```

Sans `--export`, la carte lit ce même fichier du dépôt. La carte refuse, avec un message nommant la cause et sans rien dessiner :

- un fichier absent ou illisible, ou un `version_format` différent de 3 ;
- un corps central inconnu, ou un cycle de corps centraux ;
- des orbites de planètes d'époques différentes, ou aucune planète ;
- pas exactement une étoile sans orbite, ou un autre corps sans orbite ;
- un type de corps absent du tableau du §3.3, ou un repère d'orbite autre que `ecliptic_j2000` ;
- la constante `au_m` absente.

Elle n'écrit aucun fichier.

### 3.2 Date et positions

1. La carte s'ouvre à la date de l'époque des orbites des planètes (date de l'export), à 00:00 TDB.
2. L'heure est affichée (HH:MM), avec le temps écoulé depuis la date d'ouverture, qui est le temps du monde 0 (`docs/decisions/2026-11-27-positions-au-temps-zero.md`).
   - La date se saisit au format AAAA-MM-JJ et place le temps à 00:00 ; une saisie invalide est signalée et la date ne change pas.
   - Un bouton met en lecture ou en pause. En lecture, le temps avance à la vitesse choisie : à ×N, une seconde réelle vaut N secondes.
   - Un curseur règle la vitesse, de ×1 à ×10 000 000, par échelle logarithmique ; la vitesse est affichée, arrondie à deux chiffres significatifs.
   - La carte s'ouvre en pause, à ×1 000. La lecture s'arrête d'elle-même à la fin de l'année 9999.
   - C'est une vitesse de visionnage : l'horloge du jeu n'est pas touchée.
3. Chaque corps est placé par l'orbite à deux corps (simplification `two_body_propagation`, déjà acceptée) : anomalie moyenne = valeur à l'époque + mouvement moyen × écart en jours ; équation de Kepler résolue ; rotation par l'argument du périastre, l'inclinaison et le nœud ; position ajoutée à celle du corps central. Chaque corps part de sa propre époque.
4. Le Soleil, sans orbite, est à l'origine.
5. Aucun seuil ni limite de date : la fiche montre l'écart à l'époque, et une mention permanente à l'écran indique « positions calculées (orbite à deux corps) » et « marqueurs non à l'échelle ; de près, un corps est une sphère de rayon moyen à sa taille réelle ».

### 3.3 Dessin

Chaque corps est un marqueur rond de diamètre constant à l'écran selon son type, tant que sa taille réelle à l'écran ne le dépasse pas. Distances et formes des orbites sont à l'échelle.

| Type | Diamètre (pixels) | Couleur |
| --- | --- | --- |
| `star` | 24 | jaune |
| `planet` | 14 | bleu |
| `satellite` | 9 | gris |
| `asteroid` | 5 | brun |
| `near_earth_asteroid` | 5 | rose |
| `comet` | 5 | cyan |
| `jupiter_trojan` | 5 | olive |
| `trans_neptunian` | 5 | violet |

Les cinq derniers types sont les **petits corps** ; les filtres, noms et orbites les traitent de la même façon.

Ces réglages d'affichage, comme ceux de la caméra (§3.4), sont des données d'un fichier du projet, statut DÉCISION DE CONCEPTION, sans source.

**Taille réelle.** Un corps est dessiné à sa taille réelle dès que son diamètre apparent dépasse celui de son marqueur : une sphère de son rayon moyen (moyenne des trois rayons quand l'export les donne), simplification `spherical_body`, remplacée par la forme réelle. Un corps sans taille garde son marqueur. Alors :

- la caméra ne s'approche pas à moins de 2 rayons du corps centré ;
- les disques réels sont dessinés du plus lointain au plus proche, sous les marqueurs ;
- un marqueur situé derrière un disque n'est ni dessiné ni cliquable ;
- les stations et vaisseaux d'un tel corps sont décalés au-delà du bord de son disque.

Les lignes d'orbite sont dessinées sous les disques.

Quand deux marqueurs se recouvrent, le type le plus haut du tableau est dessiné devant et reçoit le clic ; le nom du corps recouvert est masqué.

Orbites dessinées d'office : les planètes et les **lunes de taille connue** (celles dont l'export donne une taille : 66 au 2026-11-28, Lune, Phobos et Deimos comprises). L'orbite d'une autre lune ou d'un petit corps n'est dessinée que quand il est sélectionné, sauf filtre.

L'orbite d'une lune qui tiendrait tout entière sous le marqueur de son corps central n'est ni calculée ni dessinée, même demandée par un filtre ou la sélection : elle serait cachée. Elle tient dessous quand le diamètre apparent d'une sphère de rayon égal à son apoastre, a × (1 + e), placée au corps central, ne dépasse pas celui du marqueur.

**Fluidité.** À l'ouverture, les orbites calculées pour une image totalisent au plus 10 000 segments (réglage d'affichage). Le temps par image dépend de la machine : JF le juge à l'œil (§8). Le tracé passe exactement par la position du corps à la date affichée. Une orbite de satellite suit son corps central.

### 3.4 Navigation et sélection

| Geste | Effet |
| --- | --- |
| glisser avec le bouton gauche | tourne autour du corps centré |
| molette | rapproche ou éloigne, jusqu'à 200 au ; au plus près, 2 rayons du corps centré, ou 0,00001 au s'il n'a pas de taille |
| clic sur un marqueur ou une ligne de la liste | sélectionne, centre et approche |
| Maj + clic sur un marqueur ou une ligne | désigne le corps mesuré |

L'approche règle la distance de la caméra selon l'objet cliqué, une station ou un vaisseau valant son corps :

| Corps | Distance |
| --- | --- |
| Soleil | celle de l'ouverture |
| corps qui a des satellites | 3 fois le demi-grand axe de sa lune repère ; sans repère, comme « autre » |
| satellite | 3 fois son demi-grand axe |
| autre | 0,01 au |

La **lune repère** d'un corps est la plus lointaine de ses grandes lunes (rayon moyen d'au moins 200 km), sinon la plus lointaine de ses lunes de taille connue.

Le facteur, la distance par défaut et le rayon d'une grande lune sont des réglages d'affichage ; les bornes du zoom s'appliquent. Désigner un corps mesuré ne change pas la distance.

Un clic dans le vide ne change rien. Le corps centré reste au centre quand la date change. À l'ouverture : Soleil centré et sélectionné, caméra à 80 au, vue plongeante.

### 3.5 Liste et filtres

La liste donne les corps des types affichés, triés par type (ordre du §3.3) puis par nom affiché. Le champ de recherche retient les noms contenant la saisie, sans tenir compte des majuscules ni des accents.

| Filtre | À l'ouverture |
| --- | --- |
| un par type de corps : marqueurs, noms, orbites et lignes de la liste | affiché |
| toutes les orbites de lunes | masquées |
| toutes les orbites de petits corps | masquées |
| noms des étoiles, planètes et lunes de taille connue | affichés |
| noms des petits corps | masqués |

Le nom d'une lune sans taille n'est affiché que quand elle est sélectionnée.

Le nom du corps sélectionné reste affiché. Masquer le type d'un corps ne change aucune position. Si le type du corps sélectionné est masqué, la sélection et la fiche restent, la caméra reste centrée dessus. Masquer le type du corps mesuré annule la mesure.

### 3.6 Fiche du corps

Pour le corps sélectionné : nom, type, corps central ; éléments orbitaux, repère et époque ; écart entre la date affichée et l'époque, en jours, signé ; rayons ou rayon moyen ; paramètre gravitationnel (km³/s²) ; période de rotation ; composition ; catégorie de composition, traduite, avec son statut et sans source. Chaque groupe montre sa source (clé bibliographique, fichier, date de consultation, statut). Une valeur absente est affichée « absente », jamais remplacée. Les valeurs sont celles de l'export, sans nouvel arrondi. Les simplifications provisoires qui concernent le corps sont listées, avec le phénomène qui les remplacera. Le Soleil, sans orbite, n'a ni époque ni écart.

### 3.7 Distances

En bas à gauche de la vue, une **barre d'échelle** d'au plus 160 pixels représente une longueur ronde (1, 2 ou 5 fois une puissance de dix), en au à partir de 0,1 au et en km en dessous. La vue étant en perspective, elle vaut à la distance du corps centré, qu'elle nomme.

La carte affiche la distance de la caméra au corps centré, et, quand un corps mesuré est désigné, la distance entre le centre du corps sélectionné et le sien à la date affichée. Chaque distance est donnée en au (6 chiffres significatifs) et en km (entier), avec la valeur `au_m` de l'export.

### 3.8 Noms et libellés

Tout texte affiché vient d'un fichier `.po` français du projet, distinct de ceux du client. Le nom d'un corps est sa traduction (clé `body.<identifiant>`) quand le `.po` en a une, sinon le nom de l'export, sinon l'identifiant. Les types, catégories de composition, libellés, messages de refus et identifiants des simplifications ont aussi leur clé. Les autres données de l'export (statuts, clés, noms de fichiers, classes spectrales, phénomènes de remplacement) sont affichées telles quelles.

## 4. Invariants

- `CAR-I1` La carte lit l'export et rien d'autre du monde : ni serveur, ni base, ni noyau.
- `CAR-I2` Aucun code ni fichier n'est partagé avec le client ou le prototype.
- `CAR-I3` Aucune valeur de corps n'est écrite dans le code ni estimée.
- `CAR-I4` Le calcul (positions, dates, distances, recherche, filtres) ne dépend d'aucun nœud d'affichage.

## 5. Critères d'acceptation

Les tests emploient des exports construits par eux, aux corps et valeurs manifestement fictifs.

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| CAR-T01 | Chaque cas de refus du §3.1 donne son message et aucun corps ; un export valide donne tous ses corps. | négatif |
| CAR-T02 | Les positions égalent des valeurs calculées à la main : cercle à un quart de période, ellipse à anomalie excentrique connue, orbite inclinée et orientée, satellite autour d'un corps central, recul avant l'époque. | propriété |
| CAR-T03 | La conversion en jour julien est juste et une saisie invalide est rejetée ; la lecture avance de la durée réelle fois la vitesse, la pause l'arrête, le curseur donne la vitesse affichée, l'heure et le temps écoulé suivent. | propriété |
| CAR-T04 | L'ouverture se fait à l'époque des planètes ; l'écart à l'époque de chaque corps est signé et propre à son époque. | propriété |
| CAR-T05 | Tant que le diamètre apparent d'un corps ne le dépasse pas, le diamètre à l'écran de son marqueur est celui de son type, à toute distance de caméra ; en recouvrement, le type prioritaire reçoit le clic. | propriété |
| CAR-T06 | Clic, liste et changement de date gardent le corps choisi au centre ; le zoom reste dans ses bornes ; un clic dans le vide ne change rien. | propriété |
| CAR-T07 | La ligne d'orbite contient la position du corps ; seules les orbites prévues par les filtres sont dessinées. | propriété |
| CAR-T08 | La recherche ignore majuscules et accents et respecte le tri. | propriété |
| CAR-T09 | Chaque filtre a l'état d'ouverture et l'effet du §3.5, cas du corps sélectionné et du corps mesuré compris. | propriété |
| CAR-T10 | La fiche montre les valeurs, sources, statuts et simplifications du corps, et « absente » pour un champ omis. | propriété |
| CAR-T11 | Les distances égalent des valeurs calculées à la main, en au et en km. | propriété |
| CAR-T12 | Toute clé employée existe dans le fichier `.po`, et aucun script ni scène ne contient de texte affiché en dur. | garantie |
| CAR-T13 | La barre d'échelle a une longueur ronde, la largeur que cette longueur occupe à la distance du corps centré, au plus le maximum, et nomme ce corps. | propriété |
| CAR-T14 | Un clic sur un corps, une station ou un vaisseau, dans la vue ou la liste, règle la distance du §3.4 dans les bornes ; une mesure ne la change pas. | propriété |
| CAR-T15 | Le marqueur garde sa taille tant que le diamètre apparent ne le dépasse pas, puis suit ce diamètre ; la caméra s'arrête à 2 rayons du corps centré, ou à 0,00001 au sans taille ; un marqueur caché par un disque disparaît ; les stations restent hors du disque. | propriété |
| CAR-T16 | Sont tracées d'office les orbites des planètes et des lunes de taille connue ; les autres à la sélection ou par leur filtre ; une orbite de lune cachée sous le marqueur de son corps central n'est pas calculée. | propriété |
| CAR-T17 | À l'ouverture d'un export construit avec 8 planètes, 66 lunes de taille connue, 390 autres lunes et 1 100 petits corps, les segments d'orbite d'une image ne dépassent pas le plafond. | garantie |
| CAR-T18 | Le nom affiché est la traduction, sinon le nom de l'export, sinon l'identifiant. | propriété |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| champ facultatif absent (taille, rotation, composition) | corps dessiné ; « absente » dans la fiche |
| corps sans nom dans le `.po` et sans nom dans l'export | identifiant affiché |
| lune sans taille connue sélectionnée | orbite et nom affichés ; la distance d'approche suit son demi-grand axe |
| date très éloignée de l'époque | calculée, écart affiché |
| deux corps au même point de l'écran, même type | le premier par identifiant reçoit le clic |

## 7. Choix techniques (tranchés par Claude, signalés)

- Calculs en flottants 64 bits ; avant dessin, positions rapportées au corps centré et remises à l'échelle (les vecteurs de Godot sont en 32 bits).
- Axe vertical de la vue : le nord de l'écliptique.
- Tests sans module externe : un script lancé par Godot sans fenêtre, code de retour non nul au premier échec constaté.
- `tools/verifier.sh` lance ces tests et échoue si la commande `godot` est introuvable ou d'une autre version que 4.7.2. Sur ce poste : lien `~/.local/bin/godot` vers le binaire déjà téléchargé (dossier déjà ajouté au chemin par le script).
- Pour la fluidité : le nombre de segments d'une orbite petite à l'écran peut diminuer, et le calcul des marqueurs et des noms est réorganisé, sans changer ce qui est affiché.
- Glossaire, avant le code : petit corps, lune de taille connue, lune repère ; déjà ajoutés : marqueur, corps centré, corps mesuré, écart à l'époque, réglages d'affichage.

## 8. Contrôle à l'œil par JF

Les tests sans fenêtre ne jugent pas le rendu. À la livraison, JF vérifie : le système lisible à l'ouverture, la Lune séparable de la Terre en zoomant, Phobos et Deimos autour de Mars, un astéroïde, une comète et une lune nouvelle retrouvés par la liste, une date changée, la lecture fluide à l'ouverture et centrée sur Saturne.

## 9. Sources

Aucune source nouvelle : les valeurs viennent de l'export.
