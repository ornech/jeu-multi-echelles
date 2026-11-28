# Décision : accélération des vaisseaux (1 g continu, pointes à 3 g)

- **Date** : 2026-11-25
- **Statut** : acceptée, modifiée par `2026-11-28-correction-duree-terre-lune.md` (durée Terre–Lune), `2026-11-28-trajectoire-a-bascule-libre.md` (formule des durées)
- **Modifie** : `2026-11-20-valeur-de-k.md` (accélération de référence seulement)
- **Origine** : choix de JF, 2026-11-25
- **Raison du changement** : à 0,1 g, un trajet Mars–ceinture dure de 7,6 à 11,1 jours du monde, soit autant ou plus qu'une partie du prototype papier (`docs/prototype-papier.md`). JF choisit une accélération plus élevée, avec un arbitrage entre temps et carburant.

## Décision

- **Accélération maximale continue : 1 g** (environ 9,81 m/s²), au lieu de 0,1 g. Propulsion par fusion à poussée continue.
- **Pointes courtes jusqu'à 3 g** (fuite, interception), au prix d'une fatigue ou d'une blessure de l'équipage. Durée tolérable et effets : à sourcer, **SOURCE À VÉRIFIER** (section « Physiologie »). Aucune valeur n'est fixée ici.
- **Le capitaine choisit le régime à chaque trajet** : rapide (jusqu'à 1 g, coûteux en carburant) ou économique (plus lent). Décision intéressante : le temps contre le carburant.
- k, vieillissement et délais de la lumière restent fixés par `2026-11-20-valeur-de-k.md`.

## Statut de la valeur 1 g : DÉCISION DE CONCEPTION, provisoire

Elle passera en FICTION DOCUMENTÉE PROVISOIRE (`2026-11-23-fiction-documentee-technologique.md`, T1) quand la base Daedalus aura été lue, avec sa page. Le tableau ci-dessous prépare ce passage.

| Élément | Valeur | Statut |
| --- | --- | --- |
| Base réelle : paramètres de propulsion de [@bond1978daedalus] | **non lue** : la source n'a pas été consultée. Des résumés secondaires donnent poussée 7,54 MN du premier étage et masse initiale d'environ 54 000 t, soit environ 0,14 m/s² (environ 0,014 g) ; page inconnue | SOURCE À VÉRIFIER |
| Facteur explicite : rapport entre l'accélération du jeu (1 g) et la base | **à calculer** une fois la source lue (page à citer) | SOURCE À VÉRIFIER |
| Accélération du jeu : base × facteur | 1 g | DÉCISION DE CONCEPTION, provisoire |

- **T2** : ce qui est fictif est l'ingénierie (puissance, évacuation de la chaleur), pas une loi physique.
- **T3** : manque pour sourcer : un projet publié de propulsion à fusion à poussée continue de l'ordre de 1 g, et ses paramètres de puissance et de refroidissement.

## Durées de trajet

Poussée continue, accélération jusqu'à mi-parcours puis freinage : t = 2 √(d / a), a = 9,81 m/s², 1 ua = 1,496 × 10¹¹ m. Calcul refait le 2026-11-25.

| Trajet | Distance | Temps du monde | Temps réel (k = 24) |
| --- | --- | --- | --- |
| Terre–Mars (distance moyenne) | environ 225 millions de km | environ 3,5 jours | environ 3,5 h |
| Mars–ceinture, 0,7 ua | 1,05 × 10¹¹ m | environ 2,4 jours | environ 2,4 h |
| Mars–ceinture, 1,0 ua | 1,50 × 10¹¹ m | environ 2,9 jours | environ 2,9 h |
| Mars–ceinture, 1,5 ua | 2,24 × 10¹¹ m | environ 3,5 jours | environ 3,5 h |
| Terre–Lune | environ 384 000 km | environ 6,6 min | environ 16 s |
| Stations voisines | environ 10 000 km | environ 34 min | environ 1 min 25 |

Régime économique à 0,3 g : durées multipliées par environ 1,8 (Mars–ceinture : de 4,4 à 6,4 jours ; 5,2 jours pour 1,0 ua).

## Physiologie (SOURCE À VÉRIFIER)

Aucune valeur de durée ou d'effet n'est retenue sans source lue. Pistes citées (entrées a-verifier de `docs/sources.bib`) : [@nasa2022std3001v2] (exigence V2 6064 sur l'accélération soutenue), [@nasa2014hidh] (tableau 6.5-3), [@nasa2020tm20205008196]. Un résumé indique que la tolérance debout à une accélération tête-pieds est de l'ordre de 2 à 5 g et de 7 à 9 g assis ; ces exigences ne valent que pour un équipage assis. Les valeurs ne sont pas lues dans les sources elles-mêmes.

## Conséquences, sans les trancher

- Vitesse maximale de l'ordre de 1 000 km/s (environ 1 200 km/s sur 1 ua, environ 1 500 km/s Terre–Mars) : un vaisseau devient une arme cinétique ; le contrôle du trafic prend de l'importance.
- Le carburant doit coûter, faute de quoi le régime rapide domine.
- *The Expanse* (moteur Epstein) est une inspiration, pas une source.
- Une poussée continue au-delà de 1 g supposerait une fiction médicale (le « jus » de *The Expanse*) : non couverte, écartée par JF.
- Une absence de 2 jours réels (environ 48 jours du monde) et les autres conséquences de k restent celles de `2026-11-20-valeur-de-k.md`.
