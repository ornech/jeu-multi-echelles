# Outil de plans des lieux : le quartier du port

- Statut : validée par JF le 2026-12-14 ; complétée le même jour d'après ses retours sur les premiers plans (police, guichet, boutiques groupées autour du hall) et étendue aux stations et relais (anneau tournant, même recette : réponses de JF à des questions fermées)
- Date : 2026-12-14
- Porte visée : aucune (outil d'étude ; il prépare la génération des lieux de la phase 3, autorisé par anticipation : `docs/decisions/2026-12-14-derogation-outil-plans-des-lieux.md`)

## 1. Objet

Un outil dessine, à partir des données, le plan du quartier du port de chaque établissement qui a des quais. JF juge les formes à l'œil avant qu'un module de lieu soigné soit écrit. L'outil n'écrit rien dans le monde, ne matérialise aucun lieu et ne touche ni au serveur ni au client.

Il couvre les 50 établissements de `data/monde-depart/lieux.toml` : au sol (position de la forme `sol`), 12 bases secondaires à 6 quais et 6 capitales à 12 quais ; en orbite, 2 capitales, 22 stations, 4 relais et les 4 habitats de la ceinture à 6 quais. Il couvre aussi les 600 mines, une par équipe minière de `peuplement.toml`, à un seul quai (`2026-12-14-docks-des-habitats-et-des-mines.md`, proposée). Aucun quartier hors du port.

## 2. Exigences couvertes

Toutes viennent de `docs/decisions/2026-11-20-generation-des-lieux.md` (acceptée).

| Exigence | Contribution de ce composant |
| --- | --- |
| Hasard à compteur | Même données, mêmes plans ; la clé d'un tirage porte l'identifiant de l'établissement |
| Variété par des modules et une signature | Les plans s'assemblent à partir de modules de lieu ; les formes distinctes sont comptées |
| Validateurs | Un plan qui échoue est retiré au tirage suivant, jamais dessiné |
| Priorité à ce qui est écrit à la main | Aucune base au sol n'a aujourd'hui de plan écrit ; la règle s'appliquera au premier |

## 3. Entrées et sorties

| Sens | Donnée | Origine ou destination |
| --- | --- | --- |
| Entrée | établissements : identifiant, nom, genre, habitants, quais, position, État ou conseil | `data/monde-depart/lieux.toml`, lu par le chargeur existant |
| Entrée | équipes dont le type déclare des quais (les mines) | `data/monde-depart/peuplement.toml`, lu par le chargeur existant ; leur nom dépend de la racine de hasard |
| Entrée | noms des États et des conseils | `data/monde-depart/etats.toml`, lu par le chargeur existant |
| Entrée | scènes des modules de lieu | `client/lieux/<module>.tscn` |
| Entrée | recette du port | `data/lieux/port.json` |
| Sortie | une fiche par module, générée depuis sa scène | `data/lieux/modules/<module>.json` |
| Entrée | racine de hasard | argument de la commande |
| Sortie | une page HTML, un dessin par établissement | chemin donné à la commande, hors des fichiers suivis |

### 3.1 Module de lieu

La scène Godot d'un module est la seule source de sa géométrie, comme la scène de classe l'est du plan de pont (`2026-12-13-plan-de-pont-source-unique-client.md`). Elle emploie les mêmes pièces et les mêmes portes que les intérieurs de vaisseaux, sur la grille au mètre ; une porte extérieure marque un point de raccordement. Un module peut être tourné d'un quart de tour à l'assemblage.

Une commande explicite lit les scènes et écrit la fiche de chaque module : fonction, dimensions (entiers, en millimètres), points de raccordement et somme de contrôle de la scène. La fiche est générée, jamais éditée à la main. L'outil et, plus tard, le serveur ne lisent que les fiches : rien ne lit `client/` à l'exécution, le serveur peut donc tourner sur une autre machine sans le client.

Les modules de départ sont ceux de la section 3.2. Plusieurs modules peuvent remplir une même fonction : le tirage choisit entre eux. Claude écrit des scènes d'ébauche, que JF retouche dans Godot. Une scène peut aussi porter des meubles (`client/deck/interior_prop.gd`, enfants d'une pièce) : ils ne figurent pas dans la fiche, seule la somme de contrôle change.

### 3.2 Recette du port

La recette, elle aussi en données, dit ce qu'un port contient. Toutes les valeurs sont des DÉCISIONS DE CONCEPTION provisoires.

| Élément | Nombre | Origine |
| --- | --- | --- |
| au sol : aire de pose, manchon d'accès, sas | un par quai | JF, 2026-12-14 |
| en orbite : manchon d'accès, sas | un par quai | JF, 2026-12-14 (les quais sont au moyeu) |
| en orbite : moyeu, ascenseur | un de chaque | Claude, d'après le choix de l'anneau par JF |
| aile (groupe d'aires sur une même galerie) | 6 aires au plus | JF, 2026-12-14 |
| hall avec accueil de la capitainerie | un par port, sauf recette propre sans capitainerie | JF, 2026-12-14 |
| comptoir, atelier | un par aile | JF, 2026-12-14 |
| bar | un par tranche entamée de 10 000 habitants | JF, 2026-12-14 |
| police | selon le genre, si le lieu dépend d'un État : commissariat (avec cellules) et tribunal dans une capitale, poste de police dans une base secondaire, une station ou un relais | JF, 2026-12-14 |
| guichet dans le hall | un par base, tenu par l'organisation qui contrôle le lieu (État ou conseil) | JF, 2026-12-14 |
| socle : marché, cantine, clinique, dortoir, fournitures de bord | un par base | JF, 2026-12-14 |
| tirage : banque, casino, armurerie, vêtements et combinaisons, électronique, atelier de robots, prêteur sur gages, barbier, tatoueur, bains, chapelle, salle de sport, bureau des nouvelles, étal hydroponique | sans doublon ; 3, plus un par tranche entamée de 4 000 habitants, dans la limite des 14 | JF, 2026-12-14 |

Les lieux sans État (stations de la ceinture) n'ont pas de police dessinée ; ce qui en tient lieu n'est pas décidé. Les commerces tirés sont propres à la base : un nouvel essai d'assemblage ne les change pas.

Exemples : une base secondaire de 2 400 habitants a 4 boutiques tirées ; une capitale de 31 950 habitants en a 11 ; un relais de 250 habitants en a 4.

Un genre peut avoir une recette propre (`recettes_propres`) : ses éléments remplacent ceux de la recette du port, les autres sont gardés. La mine (25 personnes) a un quai, le hall, le guichet et la police si elle dépend d'une autorité (ce n'est pas le cas aujourd'hui), le socle cantine, dortoir, combinaisons et atelier, et 2 lieux tirés parmi clinique, fournitures de bord, atelier de robots et bains ; ni capitainerie ni bar. Choix de Claude, provisoire.

### 3.3 Disposition et squelettes

#### Au sol

Le hall central contient l'accueil de la capitainerie (sauf recette propre qui l'exclut), le guichet de l'organisation qui contrôle le lieu et, lorsqu'un service de police existe, son point d'accueil. Ces comptoirs sont des meubles du hall, pas des pièces séparées. Le poste de police ou le commissariat, avec ses cellules éventuelles, reste en périphérie ; les bars, ateliers et services annexes aussi. Le hall a trois portes par côté. Deux côtés opposés reçoivent les ailes d'aires de pose ; les deux autres reçoivent les allées marchandes, de courtes galeries qui partent des portes d'angle. Chaque lieu périphérique donne directement sur le hall ou sur une allée, jamais sur une galerie d'aires. Le local de police est placé en premier près du hall ; l'ordre des autres lieux est tiré.

Le squelette fixe la forme des ailes ; le tirage en choisit un par base parmi trois : le peigne (aires d'un seul côté de la galerie), le double peigne (aires des deux côtés), l'étoile (jusqu'à quatre galeries courtes partant du hall). Le tirage choisit aussi les côtés du hall consacrés aux ailes.

#### En orbite : anneau et moyeu

Une station, un relais ou une capitale orbitale a deux zones.

- **L'anneau** tourne, ce qui donne sa pesanteur. Il est dessiné déroulé : une bande dont les deux bouts se rejoignent (on sort à droite, on revient à gauche). Le hall est au milieu ; deux allées marchandes en partent, à droite et à gauche, et se raccordent l'une à l'autre à la couture. Tous les lieux sauf les postes de quai y sont, groupés au plus près du hall ; l'ascenseur est placé le premier.
- **Le moyeu** ne tourne pas : on y est sans pesanteur. Il tient les quais : une salle centrale à deux portes par côté, d'où partent les galeries (manchon d'accès et sas, sans aire de pose). Le squelette fixe leur forme comme au sol : une galerie par aile pour le peigne et le double peigne, une par quai jusqu'à huit pour l'étoile. La limite de 6 postes par galerie est la même.
- L'anneau et le moyeu ne communiquent que par l'ascenseur : on le prend dans l'anneau, on sort dans la salle du moyeu, et inversement.

Le dessin place le moyeu au-dessus de l'anneau, séparé de lui. Le plan ne fixe ni rayon ni vitesse de rotation.

#### Dégagement des postes d'accostage (demande de JF, 2026-12-14 ; texte non relu)

La rampe cargo d'un vaisseau à quai ne doit toucher aucun bâtiment. Chaque poste réserve une bande libre autour de la face où le vaisseau présente sa porte : l'entrée de l'aire de pose au sol, le bout du manchon en orbite. Seuls les modules du poste y sont admis, et deux bandes ne se recouvrent pas ; une galerie laisse donc un tronçon sur deux sans poste d'un même côté. Dimensions dans la recette (DÉCISION DE CONCEPTION, provisoire) : 18 m de large, 7 m vers la station, 8 m vers le vaisseau.

Chaque poste du monde reçoit désormais une capacité `[longueur, largeur]` correspondant à une classe amarrable. Le dégagement réel englobe cette emprise avec la marge de marquage de 1,5 m. Le tirage des postes libres suit une courbe gaussienne centrée sur 60 × 18 m ; les postes occupés au départ gardent au minimum la taille du vaisseau présent. Kourou passe de 40 à 20 quais et Lagrange de 30 à 15 afin que les grands postes puissent être placés sans recouvrement. Le plan et ses capacités sont inclus dans l'état zéro ; changer la recette demande donc un nouveau monde ou un reset explicite.

### 3.4 Commande et page

Une commande unique, avec la racine de hasard et le chemin de sortie. La page montre pour chaque établissement à quais, puis pour chaque mine, son nom, son nombre de quais et d'habitants, l'organisation qui tient le guichet, le squelette tiré et le plan à l'échelle. Chaque module porte le nom de sa fonction ; la couleur dit son rôle (poste d'aire, circulation, autorité, commerces et services). En tête : le nombre de formes distinctes (étendue des sorties du générateur) et la liste des bases de forme identique, mines non comprises (elles sont trop nombreuses pour se distinguer par la forme). Deux plans ont la même forme quand ils ont le même squelette et la même suite de fonctions raccordées.

### 3.5 Termes à ajouter au glossaire avant le code

Squelette, recette du port, aile, aire de pose, manchon d'accès, allée marchande, guichet, socle, tirage de boutiques, moyeu, anneau, ascenseur.

### 3.6 Plan en données

`places layout <racine> <fichier.json>` écrit les mêmes ports en données. Pour chaque établissement à quais, et pour chaque module posé : nom de la scène, quarts de tour, fonction, rôle, rectangle en millimètres, raccords joints. Le premier module est le centre du port. Pour une station ou un relais, le fichier donne en plus les deux bords de l'anneau et les deux pièces de l'ascenseur. Rien ne lit ce fichier dans le client.

Chaque port y reçoit une identité d'affichage, tirée de `data/lieux/styles.json` avec la racine de hasard : un matériau (couleurs des murs et du sol), une couleur d'accent et une usure ; deux ports n'ont jamais à la fois le même matériau et le même accent ; les mines tirent librement. DÉCISION DE CONCEPTION, provisoire.

## 4. Invariants

- `LX-I1` : un plan est une fonction pure des données et de la racine de hasard.
- `LX-I2` : ajouter, retirer ou déplacer un autre établissement dans le fichier ne change pas le plan d'une base.
- `LX-I3` : un port dessiné a exactement un poste par quai (une aire au sol, un sas en orbite), et chaque lieu est joignable depuis chaque sas, ascenseur compris.
- `LX-I4` : deux modules d'un plan ne se recouvrent jamais.
- `LX-I5` : aucun nom de module, de fonction ni de squelette de base n'est écrit dans le code hors des formes géométriques des squelettes.
- `LX-I6` : l'outil ne modifie aucun fichier suivi du dépôt.
- `LX-I7` : tout lieu qui n'est ni une circulation ni un module de poste d'aire donne directement sur le hall ou sur une allée marchande (la salle du moyeu excepté).
- `LX-I8` : en orbite, l'anneau est fermé (ses deux bouts se raccordent à la même hauteur et aucun de ses modules ne dépasse la couture) ; il n'a aucun poste de quai, le moyeu n'a ni commerce ni autorité.

L'invariant de fixité (un lieu généré ne change plus) ne s'applique pas ici : l'outil ne matérialise rien. Tant que les plans ne sont pas dans le jeu, changer la recette change les dessins, et c'est le but.

## 5. Critères d'acceptation

| Id | Exigence | Test | Nature |
| --- | --- | --- | --- |
| `LX-T01` | `LX-I1` | Deux exécutions sur les mêmes données et la même racine donnent la même page, octet pour octet. | automatique |
| `LX-T02` | `LX-I2` | Sur des établissements de test, en retirer un laisse les plans des autres identiques. | exemple |
| `LX-T03` | `LX-I3`, `LX-I4` | Sur les 50 établissements et 100 racines, chaque port passe les validateurs. | propriété |
| `LX-T04` | recette | Une base de test à 12 quais et 25 000 habitants a 12 aires, deux ailes, un hall avec accueil de la capitainerie, trois bars. | exemple |
| `LX-T05` | validateurs | Une recette impossible à satisfaire échoue avec l'identifiant de la base, après un nombre borné de tirages, sans page partielle. | exemple |
| `LX-T06` | `LX-I5` | Renommer un module de test (scène et fiche) ne demande aucune retouche du code. | exemple |
| `LX-T07` | section 3.1 | Une fiche dont la somme de contrôle ne correspond plus à sa scène fait échouer les tests. | automatique |
| `LX-T08` | `LX-I7` | Sur les 50 établissements et 100 racines, chaque lieu donne sur le hall ou sur une allée. | propriété |
| `LX-T09` | police, guichet | La police d'une base de test suit son genre ; sans État, aucun accueil de police ; sans organisation au contrôle, aucun guichet. Les accueils sont dans le hall et les locaux de police restent périphériques. | exemple |
| `LX-T10` | socle et tirage | Le socle est toujours présent ; les boutiques tirées sont sans doublon, au nombre de la formule, et plus nombreuses dans une base plus peuplée. | exemple |
| `LX-T12` | dégagement | Sur toutes les bases et 20 racines, aucun autre module ni aucune autre bande ne touche la bande d'un poste. | propriété |
| `LX-T11` | `LX-I8` | Sur les 32 établissements en orbite et 100 racines, l'anneau est fermé et les zones ne se touchent que par l'ascenseur. | propriété |
| `LX-T13` | section 3.6 | Le plan en données nomme la scène et les quarts de tour de chaque module. | exemple |
| `LX-T14` | section 3.6 | Chaque port a une identité tirée des données, la même à racine égale ; aucune paire matériau et accent n'est partagée. | exemple |
| `LX-T15` | section 3.2, mines | Chaque équipe d'un genre à quais a son plan : un seul quai, le socle de sa recette, pas de capitainerie ; même racine, mêmes mines. | exemple |

Le jugement des formes par JF n'est pas un test : c'est le but de l'outil.

## 6. Cas limites

- Un établissement sans quai : aucun dessin, il est signalé en tête de page.
- Les deux allées ne finissent pas à la même hauteur : le tirage suivant est essayé.
- Deux ailes qui se recouvrent sur un squelette : le validateur refuse, le tirage suivant est essayé.
- Aucun module pour une fonction demandée par la recette : erreur de chargement qui nomme la fonction.

Hors périmètre : la signature d'établissement (matériaux, palette, usure, signalétique), le repère fait main par quartier, les occupants, les objets et leurs accès, les schémas `schemas/lieux/`, le raccordement au serveur et au client. Tout cela reste dû avant qu'un lieu généré entre dans le jeu.

## 7. Questions ouvertes

Aucune en attente. Réponses de JF le 2026-12-14 : les modules sont des scènes Godot ; la recette va dans `data/lieux/port.json` ; l'outil est codé maintenant, par dérogation ; police dans tout État, selon la taille de la base ; un guichet par base pour l'organisation qui contrôle le lieu ; un socle partout et le reste tiré ; 3 boutiques tirées, plus une par tranche entamée de 4 000 habitants ; stations en anneau tournant ; relais avec la même recette.

À trancher avant l'entrée dans le jeu, pas pour l'outil : la pesanteur d'un anneau. Un anneau de relais fait quelques dizaines de mètres de long, soit une rotation rapide ou une pesanteur faible.

## 8. Sources

Aucune source externe : les valeurs de la section 3.2 sont des décisions de conception.
