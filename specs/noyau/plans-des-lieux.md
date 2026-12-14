# Outil de plans des lieux : le quartier du port des bases au sol

Statut : validée par JF le 2026-12-14
Date : 2026-12-14
Porte visée : aucune (outil d'étude ; il prépare la génération des lieux de la phase 3, autorisé par anticipation : `docs/decisions/2026-12-14-derogation-outil-plans-des-lieux.md`)

## 1. Objet

Un outil dessine, à partir des données, le plan du quartier du port de chaque base au sol. JF juge les formes à l'œil avant qu'un module de lieu soigné soit écrit. L'outil n'écrit rien dans le monde, ne matérialise aucun lieu et ne touche ni au serveur ni au client.

Il couvre les 18 établissements dont la position a la forme `sol` dans `data/monde-depart/lieux.toml` : 12 bases secondaires à 6 quais et 6 capitales à 12 quais. Les stations, relais et habitats sont hors périmètre ; leurs squelettes viendront après ce jugement.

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
| Entrée | établissements : identifiant, nom, genre, habitants, quais, position | `data/monde-depart/lieux.toml`, lu par le chargeur existant |
| Entrée | scènes des modules de lieu | `client/lieux/<module>.tscn` |
| Entrée | recette du port | `data/lieux/port.json` |
| Sortie | une fiche par module, générée depuis sa scène | `data/lieux/modules/<module>.json` |
| Entrée | racine de hasard | argument de la commande |
| Sortie | une page HTML, un dessin par base | chemin donné à la commande, hors des fichiers suivis |

### 3.1 Module de lieu

La scène Godot d'un module est la seule source de sa géométrie, comme la scène de classe l'est du plan de pont (`2026-12-13-plan-de-pont-source-unique-client.md`). Elle emploie les mêmes pièces et les mêmes portes que les intérieurs de vaisseaux, sur la grille au mètre ; une porte extérieure marque un point de raccordement. Un module peut être tourné d'un quart de tour à l'assemblage.

Une commande explicite lit les scènes et écrit la fiche de chaque module : fonction, dimensions (entiers, en millimètres), points de raccordement et somme de contrôle de la scène. La fiche est générée, jamais éditée à la main. L'outil et, plus tard, le serveur ne lisent que les fiches : rien ne lit `client/` à l'exécution, le serveur peut donc tourner sur une autre machine sans le client.

Les modules de départ sont : aire de pose, manchon d'accès, sas, galerie, hall, comptoir, capitainerie, bar, atelier. Plusieurs modules peuvent remplir une même fonction : le tirage choisit entre eux. Claude écrit des scènes d'ébauche, que JF retouche dans Godot.

### 3.2 Recette du port

La recette, elle aussi en données, dit ce qu'un port contient. Valeurs retenues par JF le 2026-12-14 (DÉCISION DE CONCEPTION, provisoires) :

| Élément | Nombre |
| --- | --- |
| aire de pose, manchon d'accès, sas | un par quai |
| aile (groupe d'aires sur une même galerie) | 6 aires au plus |
| hall, capitainerie | un par port |
| comptoir, atelier | un par aile |
| bar | un par tranche entamée de 10 000 habitants |

Une base secondaire a donc une aile ; une capitale en a deux, reliées au même hall.

### 3.3 Squelettes

Le squelette fixe la forme d'ensemble ; le tirage en choisit un par base parmi trois : le peigne (aires d'un seul côté de la galerie), le double peigne (aires des deux côtés), l'étoile (galeries courtes rayonnant du hall). Le tirage choisit aussi le côté et l'ordre des lieux de service.

### 3.4 Commande et page

Une commande unique, avec la racine de hasard et le chemin de sortie. La page montre pour chaque base son nom, son nombre de quais et d'habitants, le squelette tiré et le plan à l'échelle, chaque fonction nommée et coloriée. En tête : le nombre de formes distinctes (étendue des sorties du générateur) et la liste des bases de forme identique. Deux plans ont la même forme quand ils ont le même squelette et la même suite de fonctions raccordées.

### 3.5 Termes à ajouter au glossaire avant le code

Squelette, recette du port, aile, aire de pose, manchon d'accès.

## 4. Invariants

- `LX-I1` : un plan est une fonction pure des données et de la racine de hasard.
- `LX-I2` : ajouter, retirer ou déplacer un autre établissement dans le fichier ne change pas le plan d'une base.
- `LX-I3` : un port dessiné a exactement une aire par quai, et chaque lieu est joignable depuis chaque sas.
- `LX-I4` : deux modules d'un plan ne se recouvrent jamais.
- `LX-I5` : aucun nom de module, de fonction ni de squelette de base n'est écrit dans le code hors des formes géométriques des squelettes.
- `LX-I6` : l'outil ne modifie aucun fichier suivi du dépôt.

L'invariant de fixité (un lieu généré ne change plus) ne s'applique pas ici : l'outil ne matérialise rien. Tant que les plans ne sont pas dans le jeu, changer la recette change les dessins, et c'est le but.

## 5. Critères d'acceptation

| Id | Exigence | Test | Nature |
| --- | --- | --- | --- |
| `LX-T01` | `LX-I1` | Deux exécutions sur les mêmes données et la même racine donnent la même page, octet pour octet. | automatique |
| `LX-T02` | `LX-I2` | Sur des établissements de test, en retirer un laisse les plans des autres identiques. | exemple |
| `LX-T03` | `LX-I3`, `LX-I4` | Sur les 18 bases et 100 racines, chaque port passe les validateurs. | propriété |
| `LX-T04` | recette | Une base de test à 12 quais et 25 000 habitants a 12 aires, deux ailes, un hall, une capitainerie, trois bars. | exemple |
| `LX-T05` | validateurs | Une recette impossible à satisfaire échoue avec l'identifiant de la base, après un nombre borné de tirages, sans page partielle. | exemple |
| `LX-T06` | `LX-I5` | Renommer un module de test (scène et fiche) ne demande aucune retouche du code. | exemple |
| `LX-T07` | section 3.1 | Une fiche dont la somme de contrôle ne correspond plus à sa scène fait échouer les tests. | automatique |

Le jugement des formes par JF n'est pas un test : c'est le but de l'outil.

## 6. Cas limites

- Une base au sol sans quai : aucun dessin, elle est signalée en tête de page.
- Deux ailes qui se recouvrent sur un squelette : le validateur refuse, le tirage suivant est essayé.
- Aucun module pour une fonction demandée par la recette : erreur de chargement qui nomme la fonction.

Hors périmètre : la signature d'établissement (matériaux, palette, usure, signalétique), le repère fait main par quartier, les occupants, les objets et leurs accès, les schémas `schemas/lieux/`, le raccordement au serveur et au client. Tout cela reste dû avant qu'un lieu généré entre dans le jeu.

## 7. Questions ouvertes

Aucune. Réponses de JF le 2026-12-14 : les modules sont des scènes Godot ; les valeurs de la section 3.2 sont retenues et vont dans `data/lieux/port.json` ; l'outil est codé maintenant, par dérogation.

## 8. Sources

Aucune source externe : les valeurs de la section 3.2 sont des décisions de conception.
