# Composant du noyau : mise en orbite autour d'un astre sans station

- Statut : proposée par Claude ; choix de JF du 2026-12-25 (section 7)
- Date : 2026-12-25
- Porte visée : aucune en propre (dérogation de phase, comme le saut)
- Origine : demande de JF du 2026-12-25 : « quand un astre n'a pas de base ou de station, on devrait pouvoir choisir une orbite autour de cet astre ; à la sortie du saut, au lieu d'entamer une procédure d'approche, on entame une mise en orbite selon les paramètres configurés »
- Cadre : `saut-et-emergence.md`, `positions-orbitales.md`, `docs/decisions/2026-12-04-navigation-vers-stations-et-astres.md` (proposée)
- Source des règles : troisième loi de Kepler pour le mouvement ; altitudes permises : CHOIX FICTIF provisoire (section 4)

## 1. Objet

Un saut mène à une station ou, faute de station, sur une orbite circulaire autour de l'astre. Exemple : depuis Pallas, Alma choisit Saturne sur PLAN, règle ALT sur 87 348 km et SENS sur DIRECT, part puis tire. À l'émergence, le vaisseau glisse trente minutes jusqu'à son cercle, puis tourne autour de Saturne en 15 h 45 environ, sans dépenser de carburant, jusqu'au départ suivant.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| planètes et grandes lunes sans station | réponse de JF du 2026-12-25 |
| portée d'un saut inchangée, hors portée dite par une valeur | réponse de JF du 2026-12-25 |
| textes des écrans : un paramètre et une valeur, jamais une phrase | demande de JF du 2026-12-25 |

## 3. Comportement

### 3.1 Astres proposés

Le monde de départ reçoit un lieu au centre de chaque astre du catalogue `corps` qui a un `parametre_gravitationnel` et aucun établissement. Ce lieu porte la clé de libellé de l'astre, n'a pas de dock, n'appartient à personne et n'entre ni dans le commerce, ni dans la police, ni dans les trajets des autres vaisseaux.

Le message `sky` donne ces astres dans `orbits`, avec l'altitude la plus basse, la plus haute et le paramètre gravitationnel.

### 3.2 Ordre

L'ordre de saut porte, pour un tel astre, `altitude_m` (au-dessus du rayon moyen) et `retrograde`. Il est refusé, `departure.bad_orbit`, s'il manque une altitude pour un astre, s'il en porte une pour une station, ou si elle sort des bornes. Toutes les règles du saut s'appliquent (réserve, surcharge, freinage automatique). Un saut vers l'astre autour duquel le vaisseau tourne déjà est refusé. On ne rejoint pas une orbite par un vol ordinaire.

### 3.3 Insertion et cercle

1. Le vaisseau émerge du côté d'où il vient, à la limite de la zone de contrôle, ou à mi-chemin si le lieu quitté est plus proche, et jamais à moins d'un quart de rayon de son orbite.
2. Il rejoint le cercle en `approach_duration` (trente minutes), dans le sens demandé et à la vitesse du cercle, par un trajet qui contourne l'astre (`trajectoire-a-bascule-libre.md`, 3.6). Aucun carburant n'est brûlé, comme pour l'approche d'une station après un saut (simplification de la règle 6 de `saut-et-emergence.md`).
3. Il suit ensuite le cercle, à la vitesse que donne la masse de l'astre : *n*² = *GM* / *r*³. Il accompagne l'astre dans son propre mouvement.
4. De l'approche ou du cercle, le vaisseau repart par un saut, sans dégagement ni freinage, ou par un vol ordinaire.
5. Un vaisseau qui en rejoint un autre en orbite tourne avec lui.

Le message `pilot` porte `vessel.orbit` pendant l'approche et sur le cercle, et un `flight` sans poussée pendant l'approche seulement.

### 3.4 Pages et vue du poste de pilotage

| Page | Orbite |
| --- | --- |
| PLAN | l'astre est listé comme « Saturne (orbite) » ; ALT parcourt cinq altitudes, de la plus basse à la plus haute, SENS alterne DIRECT et RÉTROGRADE ; elles ne valent que pour cet astre. L'estimation donne altitude, sens et durée d'un tour. À l'ouverture : l'altitude la plus haute, au-delà des anneaux de Saturne. Hors d'un quai, un changement règle aussitôt la manette. L'astre déjà orbité n'est pas listé. |
| PLAN, toute destination | HORS PORTÉE dans la liste quand la réserve pleine ne suffit pas ; l'estimation donne alors les deux valeurs, « 20,7 UA > 8,0 UA » |
| NAV | carte centrée sur l'astre, avec le cercle ; vitesse et altitude par rapport à lui ; titre « ORBITE : Saturne · 87 348 km » |
| PROG | deux étapes, Émergence et En orbite |
| Pare-brise | le nez suit la trajectoire, abaissé pour que l'horizon de l'astre reste en vue |

Pendant le glissement, le client montre une allure qui ralentit jusqu'à la vitesse de l'orbite ; le noyau n'en fixe que les deux bouts.

## 4. Valeurs

| Valeur | Contenu | Statut |
| --- | --- | --- |
| `parametre_gravitationnel` | *GM* de l'astre, en millionièmes de km³/s² | RÉEL, sources de l'export astronomique |
| altitude la plus basse | la moitié du rayon de l'astre, au moins 200 km | CHOIX FICTIF provisoire |
| altitude la plus haute | une fois et demie le rayon | CHOIX FICTIF provisoire |

Astres ajoutés au catalogue : Mercure, Vénus, Jupiter, Saturne, Uranus, Neptune, Io, Europe, Ganymède, Callisto, Titan et Triton.

Avec une portée de 8 UA, Saturne ne s'atteint pas d'un seul saut depuis la Terre : il faut une étape, à Jupiter ou dans la ceinture. Uranus et Neptune restent hors d'atteinte.

## 5. Simplifications provisoires

| Simplification | Remplacée par |
| --- | --- |
| orbite dans le plan commun, cercle parfait | orbite inclinée et elliptique |
| aucun choc avec les anneaux | anneaux dans la collision vaisseau-astre |
| pas de pesanteur en vol : le vaisseau qui quitte l'orbite au moteur part en ligne droite | intégration de la gravité |
| glissement sans carburant | manœuvre d'insertion calculée |

## 6. Tests

| Test | Renvoi | Vérifie |
| --- | --- | --- |
| MO-T01 | 3.1 | un lieu à orbiter par astre sans établissement, et aucun ailleurs |
| MO-T02 | 3.3 | le mouvement suit la masse de l'astre |
| MO-T03 | 3.3 | le cercle part de son point et se referme, dans les deux sens |
| MO-T04 | 3.3 | un saut vers un astre finit sur l'orbite demandée |
| MO-T05 | 3.1, 3.2 | l'astre est proposé avec ses altitudes ; ordre refusé sans orbite, ou hors bornes |
| MO-T06 | 3.3 | départ de l'orbite par un saut ou au moteur |
| MO-T07 | 3.3 | un vaisseau en rejoint un autre en orbite |
| MO-T08 | 3.1 | par le serveur, un joueur se met en orbite sur le monde de départ |
| MO-T09 | 3.4 | aucune rupture entre glissement et cercle ; l'astre reste sous le vaisseau |
| MO-T10 | 3.4 | PLAN : liste, ALT, SENS, ordre transmis, hors portée |
| MO-T11 | 3.4 | NAV, PLAN et PROG en orbite |

## 7. Choix de JF du 2026-12-25

- Astres : « Planètes et grandes lunes ».
- Portée du saut : « Garder 8 UA », ce qui est hors de portée étant dit sur PLAN.
