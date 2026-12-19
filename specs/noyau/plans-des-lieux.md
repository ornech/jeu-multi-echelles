# Outil de plans des lieux : le quartier du port

- Statut : validée par JF le 2026-12-14 ; complétée le même jour d'après ses retours sur les premiers plans (police, guichet, boutiques groupées autour du hall) et étendue aux stations et relais (même recette : réponses de JF à des questions fermées) ; révisée le 2026-12-18 (station par croissance en deux quartiers, fin de l'anneau, aucune pièce vide de plus de 25 m², plafonds de distance), révision validée par JF le 2026-12-18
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
| en orbite : manchon d'accès, sas | un par quai | JF, 2026-12-14 |
| nœud central, entouré des locaux de contrôle : capitainerie (sauf recette propre sans capitainerie), guichet, accueil de police s'il existe une police | un par port, seul passage ordinaire entre les deux quartiers | JF, 2026-12-14 ; nœud et locaux : JF, 2026-12-19 |
| liaison de secours, fermée, entre les deux quartiers | une par port | JF, 2026-12-19 |
| comptoir, atelier | dans le quartier des quais ; un de chaque par tranche entamée de 6 quais | JF, 2026-12-14 ; placement : Claude, 2026-12-18 |
| nœud, tronçon de couloir | autant que la croissance en demande ; 25 m² au plus chacun | JF, 2026-12-18 |
| plafonds de distance (section 3.3) | selon le nombre de quais | Claude, 2026-12-18, sur délégation de JF |
| bar | un par tranche entamée de 10 000 habitants | JF, 2026-12-14 |
| police | selon le genre, si le lieu dépend d'un État : commissariat (avec cellules) et tribunal dans une capitale, poste de police dans une base secondaire, une station ou un relais | JF, 2026-12-14 |
| guichet, local donnant sur le nœud central ou, s'il n'y a plus de place, sur le premier tronçon de la rue | un par base, tenu par l'organisation qui contrôle le lieu (État ou conseil) | JF, 2026-12-14 |
| socle : marché, cantine, clinique, dortoir, fournitures de bord | un par base | JF, 2026-12-14 |
| tirage : banque, casino, armurerie, vêtements et combinaisons, électronique, atelier de robots, prêteur sur gages, barbier, tatoueur, bains, chapelle, salle de sport, bureau des nouvelles, étal hydroponique | sans doublon ; 3, plus un par tranche entamée de 4 000 habitants, dans la limite des 14 | JF, 2026-12-14 |

Les lieux sans État (stations de la ceinture) n'ont pas de police dessinée ; ce qui en tient lieu n'est pas décidé. Les commerces tirés sont propres à la base : un nouvel essai d'assemblage ne les change pas.

Exemples : une base secondaire de 2 400 habitants a 4 boutiques tirées ; une capitale de 31 950 habitants en a 11 ; un relais de 250 habitants en a 4.

Un genre peut avoir une recette propre (`recettes_propres`) : ses éléments remplacent ceux de la recette du port, les autres sont gardés. La mine (25 personnes) a un quai, le nœud central, le guichet et la police si elle dépend d'une autorité (ce n'est pas le cas aujourd'hui), le socle cantine, dortoir, combinaisons et atelier, et 2 lieux tirés parmi clinique, fournitures de bord, atelier de robots et bains ; ni capitainerie ni bar. Choix de Claude, provisoire.

### 3.3 Disposition : la station par croissance

Pourquoi et justifications : `docs/decisions/2026-12-18-station-par-croissance.md` (acceptée) et `docs/decisions/2026-12-19-noeud-central-et-postes.md` (proposée). Une station en orbite suit le même plan qu'une base au sol (`docs/decisions/2026-12-18-exception-pesanteur-des-stations.md`, acceptée).

- **Le nœud central.** Premier module posé : une jonction de 4 × 4 m. Ses deux côtés libres reçoivent de petits locaux (4 m de façade), dans cet ordre : capitainerie (sauf recette propre qui l'exclut), accueil de police s'il existe une police, guichet ; un troisième local s'ouvre sur le premier tronçon de la rue. C'est le seul passage ordinaire entre les deux quartiers.
- **La liaison de secours.** Un couloir fermé relie aussi les quartiers, hors du nœud ; clos en temps normal, il ne raccourcit aucun trajet.
- **Le quartier des quais.** Il part d'un côté du nœud central. Il ne contient que nœuds, tronçons, postes (manchon et sas, aire de pose au sol), comptoir et atelier.
- **Le quartier de vie.** Il part des autres côtés du nœud central et contient tous les autres lieux.
- **La croissance.** Après le nœud central, les ajouts suivent l'ordre de la recette : postes, comptoir et atelier côté quais ; socle, police, bars, puis boutiques tirées côté vie. Le local de police est posé en bordure. Chaque ajout est un lieu, ou un nœud avec son tronçon, raccordé à une ouverture libre. Il prend l'emplacement libre le plus proche du nœud central à pied ; le hasard ne départage que les emplacements à égalité et le choix des modules. Un ajout qui viole un validateur est essayé à l'emplacement suivant.
- **Aucune pièce vide.** Un nœud ou un tronçon a 25 m² au plus, soit au plus 12 m de long pour 2 m de large. Une ouverture de nœud restée libre à la fin est fermée par une cloison.
- **Les postes.** Le dégagement d'un poste mesure la largeur du vaisseau plus 3 m, sa longueur plus 2 m vers l'extérieur. Les postes se rangent en jetées, sur plusieurs faces. Seuls les vaisseaux d'une classe amarrable (60 m au plus) accostent ; les autres restent en orbite.
- **Les mines** : le nœud central, un poste raccordé par un tronçon, et le quartier de vie.

**Plafonds de distance.** Les distances se mesurent à pied, par le plus court chemin, entre les portes. Un plan qui dépasse un plafond est refusé, et le tirage suivant est essayé. DÉCISIONS DE CONCEPTION provisoires, dans la recette, mesurées avec une marge (JF, 2026-12-19) :

| Quais | sas → accueil, au plus | sas → n'importe quel lieu, au plus | sas → comptoir et atelier, au plus |
| --- | --- | --- | --- |
| jusqu'à 8 | 60 m | 110 m | 90 m |
| 9 à 18 | 160 m | 210 m | 100 m |
| plus de 18 | 225 m | 310 m | 190 m |

#### Dégagement des postes d'accostage (demande de JF, 2026-12-14 ; texte non relu)

La rampe cargo d'un vaisseau à quai ne doit toucher aucun bâtiment. Chaque poste réserve une bande libre autour de la face où le vaisseau présente sa porte : l'entrée de l'aire de pose au sol, le bout du manchon en orbite. Seuls les modules du poste y sont admis ; deux bandes ne se recouvrent pas. Dimensions dans la recette (DÉCISION DE CONCEPTION, provisoire) : 18 m de large, 7 m vers la station, 8 m vers le vaisseau.

Chaque poste du monde reçoit désormais une capacité `[longueur, largeur]` correspondant à une classe amarrable. Le dégagement réel englobe cette emprise avec la marge de marquage de 1,5 m. Le tirage des postes libres suit une courbe gaussienne centrée sur 60 × 18 m ; les postes occupés au départ gardent au minimum la taille du vaisseau présent. Plan et capacités sont dans l'état zéro : changer la recette demande un nouveau monde ou un reset explicite.

### 3.4 Commande et page

Une commande unique, avec la racine de hasard et le chemin de sortie. La page montre pour chaque établissement à quais, puis pour chaque mine, son nom, son nombre de quais et d'habitants, l'organisation qui tient le guichet et le plan à l'échelle. Chaque module porte le nom de sa fonction ; la couleur dit son rôle (poste d'aire, circulation, autorité, commerces et services). En tête : le nombre de formes distinctes (étendue des sorties du générateur) et la liste des bases de forme identique, mines non comprises (elles sont trop nombreuses pour se distinguer par la forme). Deux plans ont la même forme quand ils ont la même suite d'ajouts, avec les mêmes fonctions aux mêmes raccords.

### 3.5 Termes à ajouter au glossaire avant le code

Recette du port, aire de pose, manchon d'accès, guichet, socle, tirage de boutiques, quartier des quais, quartier de vie, croissance, nœud central, locaux de contrôle, liaison de secours, tronçon, plafond de distance, amarrable.

### 3.6 Plan en données

`places layout <racine> <fichier.json>` écrit les mêmes ports en données. Pour chaque établissement à quais, et pour chaque module posé : nom de la scène, quarts de tour, fonction, rôle, rectangle en millimètres, raccords joints. Le premier module est le nœud central, centre du port. Rien ne lit ce fichier dans le client.

Chaque port y reçoit une identité d'affichage, tirée de `data/lieux/styles.json` avec la racine de hasard : un matériau (couleurs des murs et du sol), une couleur d'accent et une usure ; deux ports n'ont jamais à la fois le même matériau et le même accent ; les mines tirent librement. DÉCISION DE CONCEPTION, provisoire.

## 4. Invariants

- `LX-I1` : un plan est une fonction pure des données et de la racine de hasard.
- `LX-I2` : ajouter, retirer ou déplacer un autre établissement dans le fichier ne change pas le plan d'une base.
- `LX-I3` : un port dessiné a exactement un poste par quai (une aire au sol, un sas en orbite), et chaque lieu est joignable depuis chaque sas.
- `LX-I4` : deux modules d'un plan ne se recouvrent jamais.
- `LX-I5` : aucun nom de module ni de fonction n'est écrit dans le code.
- `LX-I6` : l'outil ne modifie aucun fichier suivi du dépôt.
- `LX-I7` : le quartier des quais ne contient que nœuds, tronçons, postes, comptoir et atelier ; le nœud central est le seul passage ordinaire entre les quartiers, en plus de la liaison de secours fermée ; aucun nœud ni tronçon ne dépasse 25 m².
- `LX-I8` : chaque plan respecte les plafonds de distance de sa recette (section 3.3) ; aucune ouverture ne reste béante.

L'invariant de fixité (un lieu généré ne change plus) ne s'applique pas ici : l'outil ne matérialise rien. Tant que les plans ne sont pas dans le jeu, changer la recette change les dessins, et c'est le but.

## 5. Critères d'acceptation

| Id | Exigence | Test | Nature |
| --- | --- | --- | --- |
| `LX-T01` | `LX-I1` | Deux exécutions sur les mêmes données et la même racine donnent la même page, octet pour octet. | automatique |
| `LX-T02` | `LX-I2` | Sur des établissements de test, en retirer un laisse les plans des autres identiques. | exemple |
| `LX-T03` | `LX-I3`, `LX-I4` | Sur les 50 établissements et 100 racines, chaque port passe les validateurs. | propriété |
| `LX-T04` | recette | Une base de test à 12 quais et 25 000 habitants a 12 aires, deux comptoirs, deux ateliers, un nœud central bordé de la capitainerie, trois bars. | exemple |
| `LX-T05` | validateurs | Une recette impossible à satisfaire échoue avec l'identifiant de la base, après un nombre borné de tirages, sans page partielle. | exemple |
| `LX-T06` | `LX-I5` | Renommer un module de test (scène et fiche) ne demande aucune retouche du code. | exemple |
| `LX-T07` | section 3.1 | Une fiche dont la somme de contrôle ne correspond plus à sa scène fait échouer les tests. | automatique |
| `LX-T08` | `LX-I7` | Sur les 50 établissements et 100 racines, les quartiers sont séparés par l'accueil seul et aucune circulation ne dépasse 25 m². | propriété |
| `LX-T09` | police, guichet | La police d'une base de test suit son genre ; sans État, aucun accueil de police ; sans organisation au contrôle, aucun guichet. Les accueils sont des locaux donnant sur le nœud central et les locaux de police restent périphériques. | exemple |
| `LX-T10` | socle et tirage | Le socle est toujours présent ; les boutiques tirées sont sans doublon, au nombre de la formule, et plus nombreuses dans une base plus peuplée. | exemple |
| `LX-T12` | dégagement | Sur toutes les bases et 20 racines, aucun autre module ni aucune autre bande ne touche la bande d'un poste. | propriété |
| `LX-T11` | `LX-I8` | Sur toutes les bases et 100 racines, chaque plan tient sous ses plafonds de distance ; une station en orbite n'a ni moyeu ni ascenseur. | propriété |
| `LX-T16` | section 3.3 | Sur une base de test, le socle est plus proche de l'accueil que les boutiques tirées ; deux racines donnent deux formes ; à 20 quais, chaque sas a un comptoir et un atelier à 30 m au plus. | exemple |
| `LX-T13` | section 3.6 | Le plan en données nomme la scène et les quarts de tour de chaque module. | exemple |
| `LX-T14` | section 3.6 | Chaque port a une identité tirée des données, la même à racine égale ; aucune paire matériau et accent n'est partagée. | exemple |
| `LX-T15` | section 3.2, mines | Chaque équipe d'un genre à quais a son plan : un seul quai, le socle de sa recette, pas de capitainerie ; même racine, mêmes mines. | exemple |

Le jugement des formes par JF n'est pas un test : c'est le but de l'outil.

## 6. Cas limites

- Un établissement sans quai : aucun dessin, il est signalé en tête de page.
- Aucune croissance ne tient sous les plafonds : après le nombre borné de tirages, l'erreur de `LX-T05` nomme la base.
- Aucun module pour une fonction demandée par la recette : erreur de chargement qui nomme la fonction.

Hors périmètre : signature d'établissement (matériaux, palette, usure, signalétique), repère fait main par quartier, occupants, objets et leurs accès, schémas `schemas/lieux/`.

## 7. Questions ouvertes

Aucune. Réponses de JF reprises aux sections 3 et 4 et dans `docs/decisions/2026-12-18-station-par-croissance.md`.

## 8. Sources

Aucune source externe : les valeurs de la section 3.2 sont des décisions de conception.
