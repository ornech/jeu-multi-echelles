# Décision : cargaison, service de ravitaillement et seconde station

- **Date** : 2026-11-28
- **Statut** : acceptée, modifiée par 2026-11-28-achats-en-credits.md, 2026-11-28-colonie-agricole-et-metaux.md
- **Concerne** : `2026-11-28-cadrage-du-transport.md` (questions ouvertes de la section 5) ; `2026-11-27-minimum-vital-des-stations.md` (proposée)
- **Origine** : réponses de JF du 2026-11-28 à des questions fermées ; rédaction de Claude ; acceptée par JF le 2026-11-28

Le calibrage du cargo témoin est dans `specs/noyau/calibrage-du-cargo-temoin.md` et n'est pas repris ici.

## 1. Cargaison (choix de JF)

| Point | Choix |
| --- | --- |
| identité | chaque caisson est un objet numéroté |
| contenu | un seul bien par caisson |
| remplissage | libre, jusqu'à la capacité du caisson |
| à l'arrivée | le contenu passe dans le stock de la station ; le caisson reste à bord, vide |

## 2. Service de ravitaillement (choix de JF)

La **réserve voulue** est celle de la règle de prix : le stock qu'une station cherche à garder (`specs/regles/prix-de-station.md`).

| Point | Choix |
| --- | --- |
| porteur | un cargo conduit par un PNJ, du même type que l'Aube, sans équipage décrit |
| départ | quand une station manque d'au moins 10 t sous sa réserve voulue et que l'autre a au moins 10 t de surplus |
| ce qui peut être pris | seulement ce qui dépasse la réserve voulue de la station de départ |
| quantité | le plus petit du manque et du surplus, dans la limite de la soute |
| plusieurs biens | caisson par caisson, le bien dont le manque est la plus grande part de sa réserve voulue |
| durée à quai | 15 minutes du monde par caisson chargé ou déchargé |
| attente | le cargo reste où il est ; il part à vide chercher la marchandise si elle est à l'autre station |
| plein | complet à chaque escale, pendant le chargement, sans temps en plus ; réserve provisoire |
| paiement | aucun : la marchandise passe d'un stock à l'autre ; simplification provisoire |
| source de la règle | aucune : DÉCISION DE CONCEPTION, simple et provisoire ; elle ne compte pour aucune porte |

## 3. Seconde station (choix de JF)

Statut des valeurs : CHOIX FICTIF.

| Point | Valeur |
| --- | --- |
| nom de la station | Comptoir de Stickney, sur Phobos |
| nom du cargo | Navette ; il démarre vide à Stickney |
| organisation au pouvoir | la même régie que B1 : une seconde organisation est un sujet gelé |
| habitants, enfants compris | 11 000 : 8 800 ouvriers et 2 200 cadres |
| consommation de référence | 11 400 kg de textile et 11 400 kg de sucre par semaine |
| production | textile : 11 400 kg ; sucre : 34 200 kg, soit 22 800 kg de plus que le besoin |
| prix, réserve de 4 semaines, sensibilités | ceux de B1 |

## 4. Conséquences

1. Le transport est écrit en trois spécifications, dans cet ordre : propriétés des modules et cargaison ; vol et carburant ; service de ravitaillement et seconde station.
2. Une station ne cède jamais sa réserve voulue : en crise chez l'exportateur, les livraisons s'arrêtent.
3. Le cargo décide en connaissant les deux stocks sur-le-champ : simplification provisoire, à remplacer par ce que la régie sait (modèle des connaissances).
4. Sans autre client, le surplus de sucre de Stickney s'accumule et son prix baisse jusqu'à ce que sa consommation rattrape.
5. Le textile de Stickney ne couvre que son propre besoin : l'application du minimum vital, où B1 importera aussi le textile, devra revoir cette valeur.

## 5. À confirmer avec la troisième spécification

| Point | Proposition de Claude |
| --- | --- |
| adultes et enfants de Stickney | ouvriers 7 200 et 1 600 ; cadres 1 800 et 400 (un cinquième de B1) |
| règles de population de Stickney | mêmes catégories que B1 |
| stocks de départ de Stickney | 4 semaines de consommation de référence |
| propriétaire de la Navette | la régie |
| régime de vol de la Navette | rapide, à 1 g ; le régime économique n'est pas calibré |

Aucun code n'est écrit par cette décision.
