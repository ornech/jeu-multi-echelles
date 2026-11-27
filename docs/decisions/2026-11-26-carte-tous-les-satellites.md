# Décision : tous les satellites des planètes sur la carte

- **Date** : 2026-11-26
- **Statut** : proposée
- **Origine** : choix de JF du 2026-11-26 (tous les satellites, puis quatre questions fermées) ; rédaction de Claude
- **Modifie** : `2026-11-26-donnees-astronomiques-de-reference.md` (§1 : liste des satellites et exclusion « autres satellites ») ; `2026-11-26-carte-fichiers-locaux-export-direct.md` (D1 : satellites, fichiers, paramètres gravitationnels). Le reste est inchangé.
- **Raison du changement** : la carte ne montre de satellites que pour la Terre et Mars.

## Décision

### D1. Corps (choix de JF)

La carte retient, en plus de la Lune, de Phobos et de Deimos, tous les satellites de Jupiter, Saturne, Uranus et Neptune que contiennent les fichiers retenus, petits satellites irréguliers compris. La copie datée fige la liste. Les satellites d'astéroïdes et d'objets transneptuniens restent exclus.

### D2. Fichiers (choix de JF)

JF choisit les fichiers à jour des satellites de ces quatre planètes, publiés par le NAIF [@naifgenerickernels], et les place avec les autres. Ni Claude ni l'outil ne font de requête. Chaque fichier suit la règle de la copie datée (empreinte et date de consultation dans le fichier d'entrée).

### D3. Masse absente (choix de JF)

Quand les fichiers ne donnent pas la masse d'un satellite, son orbite est calculée avec la seule masse de sa planète.

| Simplification provisoire | Phénomène qui la remplacera |
| --- | --- |
| `satellite_mass_neglected` : l'attraction propre du satellite est absente du calcul de ses éléments orbitaux | masse du satellite publiée par la source |

### D4. Affichage (choix de JF)

À l'ouverture, tous les satellites sont affichés : marqueurs, orbites et noms, selon les règles d'affichage existantes. L'affichage est optimisé ; le critère mesurable est fixé par la spécification d'affichage.

## Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| les planètes retenues ont tous leurs satellites connus des fichiers | vue chargée autour des planètes géantes |
| aucun satellite écarté faute de masse | écart introduit par la masse négligée non chiffré |
| aucune requête | fichiers à choisir et à placer à la main ; couverture et format à contrôler |
| même forme d'orbite pour tous les corps | fidélité de l'orbite à deux corps loin de l'époque non évaluée pour les satellites irréguliers |

## Conséquences

- Aucun code n'est écrit par cette décision.
- Les spécifications `specs/noyau/import-astronomique.md` et `specs/noyau/carte-affichage.md` sont modifiées après examen des fichiers placés, puis validées par JF avant tout code.
- L'outil ne lit aujourd'hui que les segments de type 2 ; l'examen des fichiers dira si d'autres types sont à lire.
- À l'acceptation, la ligne Statut des deux décisions modifiées renvoie à ce fichier.
