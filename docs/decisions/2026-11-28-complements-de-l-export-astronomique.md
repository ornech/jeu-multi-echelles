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
| petits corps | ajout des géocroiseurs, des troyens de Jupiter et des objets transneptuniens ; un seuil de diamètre par famille, fixé après comptage ; le critère de la ceinture principale ne change pas |
| masse | paramètre gravitationnel (GM) publié, en km³/s² ; aucune masse en kilogrammes n'est calculée ; valeur absente laissée absente |
| composition | catégorie simple par corps (par exemple rocheux, glacé, gazeux), saisie, statut DÉCISION DE CONCEPTION ; la classe spectrale et l'albédo des astéroïdes restent repris de la base |

Les réserves exploitables restent des valeurs du jeu.

## 3. Simplification (proposition de Claude)

| Simplification provisoire | Phénomène qui la remplacera |
| --- | --- |
| `simple_composition_category` : un corps est décrit par une seule catégorie | composition tirée de sources, par constituant |

## 4. Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| carte plus complète | nouveaux fichiers à télécharger et à figer |
| GM repris sans conversion ni constante ajoutée | souvent absent pour les petits corps |
| composition disponible sans recherche | trop grossière pour une règle d'extraction ; saisie lourde pour les nombreuses petites lunes |
| seuil adapté à chaque famille | diamètre inconnu pour une partie des corps, donc écartés par tout seuil |

## 5. Points ouverts

| Point | Bloque |
| --- | --- |
| seuil de diamètre de chaque famille | la liste des petits corps |
| centaures (entre Jupiter et Neptune) : non demandés | rien tant qu'ils restent exclus |
| liste des catégories de composition, corps à décrire, auteur de la saisie | le champ composition |
| planètes à satellites : GM de la planète seule ou de son système | le champ GM |

## 6. À faire à l'acceptation

La ligne Statut de la décision modifiée renvoie à ce fichier.

## Conséquences

- Aucun code ni aucune donnée n'est ajouté par cette décision.
- La spécification d'import est modifiée une fois les points ouverts tranchés, puis validée par JF avant tout code.
