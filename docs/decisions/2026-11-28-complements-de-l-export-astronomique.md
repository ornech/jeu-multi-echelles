# Décision : compléments de l'export astronomique (petits corps, paramètres gravitationnels, composition)

- **Date** : 2026-11-28
- **Statut** : proposée
- **Origine** : demande de JF du 2026-11-28 (éléments manquants dans l'export), puis questions fermées ; rédaction de Claude
- **Modifie** : `2026-11-26-donnees-astronomiques-de-reference.md` (§1 : exclusion des géocroiseurs, troyens et objets transneptuniens ; §2 : masse et composition), à l'acceptation
- **Concerne** : `2026-11-26-carte-tous-les-satellites.md` ; `specs/noyau/import-astronomique.md`
- **Raison du changement** : l'export ne contient pas tous les éléments voulus pour la carte.

## 1. Calendrier (choix de JF)

Les compléments sont menés en parallèle du module en cours, pour la carte seulement. Le moteur du monde ne connaît dans cette version que Mars, Phobos et Deimos.

## 2. Compléments (choix de JF)

| Élément | Choix |
| --- | --- |
| lunes de Jupiter, Saturne, Uranus et Neptune | `2026-11-26-carte-tous-les-satellites.md`, retenue telle quelle |
| petits corps | ajout des géocroiseurs, des troyens de Jupiter et des objets transneptuniens ; un critère par famille (§3) ; celui de la ceinture principale ne change pas |
| masse | paramètre gravitationnel (GM) publié, en km³/s², de la planète seule pour une planète à lunes ; aucune masse en kilogrammes n'est calculée ; valeur absente laissée absente |
| composition | catégorie simple par corps (par exemple rocheux, glacé, gazeux), saisie, statut DÉCISION DE CONCEPTION ; la classe spectrale et l'albédo des astéroïdes restent repris de la base |

Les réserves exploitables restent des valeurs du jeu.

## 3. Critères des petits corps (choix de JF)

| Famille | Total dans la base | Diamètre connu | Critère | Corps retenus |
| --- | --- | --- | --- | --- |
| géocroiseurs | 43 403 | 1 266 | diamètre connu supérieur à 1 km | 422 |
| troyens de Jupiter | 16 692 | 1 879 | diamètre connu supérieur à 100 km | 17 |
| transneptuniens | 8 429 | 13 | ouvert : 5 dépassent 100 km, 10 dépassent 10 km | — |

Comptage du 2026-11-28 [@jplsbdbqueryapi]. La liste résulte du critère à la date d'extraction ; la copie datée la fige.

Les fichiers locaux actuels donnent le GM de la Terre seule et de la Lune, mais seulement celui du système pour les planètes géantes : leur GM propre reste à trouver dans les fichiers de lunes à télécharger.

## 4. Simplification (proposition de Claude)

| Simplification provisoire | Phénomène qui la remplacera |
| --- | --- |
| `simple_composition_category` : un corps est décrit par une seule catégorie | composition tirée de sources, par constituant |

## 5. Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| carte plus complète | nouveaux fichiers à télécharger et à figer |
| GM repris sans conversion ni constante ajoutée | souvent absent pour les petits corps |
| composition disponible sans recherche | trop grossière pour une règle d'extraction ; saisie lourde pour les nombreuses petites lunes |
| seuil adapté à chaque famille | diamètre inconnu pour une partie des corps, donc écartés par tout seuil |

## 6. Points ouverts

| Point | Bloque |
| --- | --- |
| critère des transneptuniens | la liste de cette famille |
| centaures (entre Jupiter et Neptune) : non demandés | rien tant qu'ils restent exclus |
| liste des catégories de composition, corps à décrire, auteur de la saisie | le champ composition |
| GM propre des planètes géantes : présence dans les fichiers de lunes à vérifier | ce champ pour ces planètes |

## 7. À faire à l'acceptation

La ligne Statut de la décision modifiée renvoie à ce fichier.

## Conséquences

- Aucun code ni aucune donnée n'est ajouté par cette décision.
- La spécification d'import est modifiée une fois les points ouverts tranchés, puis validée par JF avant tout code.
