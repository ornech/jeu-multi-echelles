# Décision : compléments de l'export astronomique (petits corps, paramètres gravitationnels, composition)

- **Date** : 2026-11-28
- **Statut** : acceptée, modifiée par 2026-11-28-cometes-et-pluton.md (JF, 2026-11-28)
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
| composition | une catégorie par corps majeur (§4), saisie, statut DÉCISION DE CONCEPTION ; la classe spectrale et l'albédo des astéroïdes restent repris de la base |

Les réserves exploitables restent des valeurs du jeu.

## 3. Critères des petits corps (choix de JF)

| Famille | Total dans la base | Diamètre connu | Critère | Corps retenus |
| --- | --- | --- | --- | --- |
| géocroiseurs | 43 403 | 1 266 | diamètre connu supérieur à 1 km | 422 |
| troyens de Jupiter | 16 692 | 1 879 | diamètre connu supérieur à 100 km | 17 |
| transneptuniens | 8 429 | 13 | magnitude absolue (H) inférieure à 6 | 488 |

La magnitude absolue H mesure l'éclat d'un corps (plus petite, plus brillant) ; la base la donne pour 8 427 transneptuniens ; parmi les 488 retenus, diamètre connu : 1.

Avec la ceinture principale et les planètes, la carte passe de 222 à 1 149 corps, nouvelles lunes non comprises.

Comptage du 2026-11-28 [@jplsbdbqueryapi]. La liste résulte du critère à la date d'extraction ; la copie datée la fige.

Les fichiers locaux actuels donnent le GM de la Terre seule et de la Lune, mais seulement celui du système pour les planètes géantes : leur GM propre reste à trouver dans les fichiers de lunes à télécharger.

## 4. Composition (choix de JF)

- Cinq catégories : rocheux, métallique, glacé, géante gazeuse, géante de glaces.
- Critère : la catégorie décrit ce qui domine la surface et les couches externes.
- Valeurs proposées par Claude à partir de ses connaissances générales, sans source, validées par JF le 2026-11-28 ; statut DÉCISION DE CONCEPTION.
- Les autres corps restent sans catégorie, le Soleil compris.

| Catégorie | Corps |
| --- | --- |
| rocheux | Mercure, Vénus, Terre, Mars ; Lune, Phobos, Deimos, Io ; Cérès, Vesta |
| métallique | Psyché (nature encore discutée) |
| glacé | Europe, Ganymède, Callisto ; Mimas, Encelade, Téthys, Dioné, Rhéa, Titan, Japet ; Miranda, Ariel, Umbriel, Titania, Obéron ; Triton ; Pluton, Éris, Haumea, Makémaké |
| géante gazeuse | Jupiter, Saturne |
| géante de glaces | Uranus, Neptune |

Un corps de ce tableau n'est décrit que s'il figure dans l'export.

## 5. Simplification (proposition de Claude)

| Simplification provisoire | Phénomène qui la remplacera |
| --- | --- |
| `simple_composition_category` : un corps est décrit par une seule catégorie | composition tirée de sources, par constituant |

## 6. Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| carte plus complète | nouveaux fichiers à télécharger et à figer ; affichage à optimiser pour ce volume |
| GM repris sans conversion ni constante ajoutée | souvent absent pour les petits corps |
| composition disponible sans recherche | trop grossière pour une règle d'extraction ; seuls les corps majeurs sont décrits |
| seuil adapté à chaque famille | diamètre inconnu pour une partie des corps : écartés par un seuil de diamètre, ou affichés sans taille |

## 7. Points ouverts

| Point | Bloque |
| --- | --- |
| Pluton : orbite et rayon tirés des fichiers locaux ou de la base | la spécification d'import |
| centaures (entre Jupiter et Neptune) : non demandés | rien tant qu'ils restent exclus |
| GM propre des planètes géantes : présence dans les fichiers de lunes à vérifier | ce champ pour ces planètes |

## 8. À faire à l'acceptation

La ligne Statut de la décision modifiée renvoie à ce fichier.

## Conséquences

- Aucun code ni aucune donnée n'est ajouté par cette décision.
- La spécification d'import est modifiée une fois les points ouverts tranchés, puis validée par JF avant tout code.
