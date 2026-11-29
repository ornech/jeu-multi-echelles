# Calibrage du cargo témoin

- Statut : valeurs des sections 2 et 3 choisies par JF le 2026-11-28 (questions fermées) ; rédaction de Claude
- Date : 2026-11-28
- Porte visée : aucune en propre ; préalable au transport de marchandises
- Met en œuvre `docs/decisions/2026-11-28-cadrage-du-transport.md`, section 3, et `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md` (acceptées) ; complète `specs/noyau/catalogue-des-vaisseaux.md`

## 1. Objet

Donner à la seule classe de vaisseau du catalogue, `light_freighter`, les valeurs que le transport lira : masse, charge en caissons, poussée, vitesse d'éjection, capacité de carburant.

La **vitesse d'éjection** est la vitesse à laquelle la matière sort des tuyères : à poussée égale, plus elle est haute, moins le vaisseau brûle de carburant.

Hors périmètre : écriture des propriétés dans le catalogue et le modèle de données, chargement d'une cargaison, consommation en jeu, plein, régime économique, pointes à 3 g, puissance et chaleur du réacteur. Aucun code et aucun changement des données par cette spécification.

## 2. Valeurs choisies

Toutes sont au statut **DÉCISION DE CONCEPTION**, sans source, provisoires (`docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md`). Ce qui les remplacera : des modules aux caractéristiques sourcées ; pour la propulsion, la base Daedalus une fois lue.

| Grandeur | Valeur | Unité | Portée par |
| --- | --- | --- | --- |
| masse à vide du vaisseau | 60 000 | kg | somme des modules (section 3) |
| caissons par soute | 4 | caisson | `hold` |
| marchandise par caisson | 10 000 | kg | `hold` |
| vitesse d'éjection | 1 000 000 | m/s | `thruster` |
| capacité de carburant | 24 000 | kg | réservoir, module ajouté |
| poussée par propulseur | 608 220 | N | `thruster`, déduite (section 4) |

La charge d'un voyage est donc de 40 000 kg. La masse au départ, chargé et plein fait, est de 124 000 kg.

Simplification provisoire : un caisson vide n'a pas de masse propre ; celle des quatre caissons est comptée dans la soute, qu'ils soient à bord ou non. Elle sera remplacée par la masse de chaque caisson, avec la vue « cargaison » du modèle de données.

## 3. Modules

Un module de réservoir s'ajoute au système de propulsion de la classe, en un exemplaire.

| Module | Quantité | Masse unitaire (kg) |
| --- | --- | --- |
| `hull` | 1 | 15 000 |
| `fusion_reactor` | 1 | 15 000 |
| `thruster` | 2 | 4 000 |
| `radiator` | 1 | 8 000 |
| `hold` (caissons vides compris) | 1 | 3 500 |
| `generator` | 1 | 3 000 |
| `recycler` | 1 | 2 000 |
| réservoir (vide) | 1 | 2 000 |
| `infirmary` | 1 | 1 500 |
| `airlock_control` | 1 | 1 000 |
| `flight_computer` | 1 | 500 |
| `antenna` | 1 | 500 |
| **Total** | | **60 000** |

## 4. Valeurs déduites

**Poussée.** JF a choisi 1 g même à pleine charge. La poussée totale est la masse maximale au départ fois 9 810 mm/s² : 124 000 kg × 9,81 m/s² = 1 216 440 N, répartis également entre les deux propulseurs. Un vaisseau plus léger n'accélère pas davantage : en régime rapide, la poussée est réduite pour rester à 1 g.

**Consommation.** Les chiffres qui suivent contrôlent le calibrage ; la règle de consommation sera écrite avec le transport. Carburant brûlé = masse au départ × (1 − exp(−a × t / v)), avec a l'accélération, t la durée du trajet et v la vitesse d'éjection. Trajets entre Deimos et Phobos à 1 g, calculés hors du dépôt (orbites circulaires de `specs/noyau/positions-orbitales.md`) :

| Trajet (durée) | Chargé, plein fait (124 t) | Sans cargaison, plein fait (84 t) |
| --- | --- | --- |
| moyen (52 min) | 3,7 t | 2,5 t |
| le plus long (61 min) | 4,4 t | 3,0 t |

Un plein couvre les six trajets d'une semaine de service. Réserve : six trajets les plus longs d'affilée, au départ à 124 t, demanderaient 24,03 t, soit 30 kg de plus que le réservoir.

**Puissance.** Le jet représente environ 608 GW à pleine poussée. Aucune règle ne lit cette grandeur ; ce n'est pas une propriété du catalogue.

## 5. Calcul des propriétés du vaisseau

Selon les agrégations admises (`specs/noyau/catalogue-des-vaisseaux.md`, section 3) :

| Propriété calculée | Agrégation | Résultat |
| --- | --- | --- |
| masse à vide | somme | 60 000 kg |
| poussée | somme | 1 216 440 N |
| vitesse d'éjection | minimum des modules qui la déclarent | 1 000 000 m/s |
| capacité de carburant | somme | 24 000 kg |
| nombre de caissons | somme | 4 |
| marchandise par caisson | minimum des modules qui la déclarent | 10 000 kg |

## 6. Suite

La spécification du transport dira comment une propriété est déclarée dans les données et transmise au noyau, ajoutera les termes au glossaire, puis fera entrer ces valeurs et le module de réservoir au catalogue et dans le monde de référence. Restent à décider : la vue « cargaison » (identité d'un caisson, remplissage partiel), la seconde station, qui décide d'un voyage et selon quoi, le lieu et le moment du plein.
