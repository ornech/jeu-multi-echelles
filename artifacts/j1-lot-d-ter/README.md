# J1 Lot D ter — paramétrage temporel global de D4

Mesures calculées par le noyau Rust, au temps ×1. Les 25 couples scénario/contour comparent l'historique, le Lot C, le Lot D bis et le Lot D ter aux jerks 2,5, 5 et 10 m/s³.

## Algorithme

La géométrie de D4 (inchangée) est parcourue avec pour inconnue h(x) = (dx/dt)², x étant le paramètre global de la courbe. Vitesse, accélération et jerk vectoriels, termes de rotation du corps compris, s'écrivent en fonction de h, h′, h″ et des dérivées exactes de la courbe. h est une spline cubique ; le temps total est minimisé par une méthode de barrière (Newton, système bande), toutes les contraintes en même temps. Les mailles qui dépassent une limite sont raffinées, puis un seul contrôle au pas de 10 ms accepte ou refuse le résultat : aucun ralentissement après coup.

## Résultats agrégés

| Génération | Acceptées | Refusées | Durée médiane (s) | Vitesse max (m/s) | Jerk D4 max (m/s³) | Calcul médian (ms) | Calcul max (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Historique | 25 | 0 | 1189.718 | 4871.466 | 14.959 | — | — |
| Lot C | 25 | 0 | 418.985 | 13404.704 | 607.720 | — | — |
| Lot D initial · 2,5 m/s³ | 13 | 12 | 9204.755 | 926.333 | 2.441 | — | — |
| Lot D initial · 5 m/s³ | 24 | 1 | 4543.588 | 1058.446 | 4.948 | — | — |
| Lot D initial · 10 m/s³ | 25 | 0 | 3156.969 | 1700.863 | 9.726 | — | — |
| Lot D bis · 2,5 m/s³ | 17 | 8 | 1106.504 | 673.346 | 2.500 | 2326 | 7867 |
| Lot D bis · 5 m/s³ | 19 | 6 | 854.463 | 939.290 | 5.000 | 1595 | 9033 |
| Lot D bis · 10 m/s³ | 18 | 7 | 710.308 | 1281.181 | 10.000 | 1057 | 8392 |
| Lot D ter · 2,5 m/s³ | 25 | 0 | 377.562 | 19259.526 | 2.500 | 53 | 118 |
| Lot D ter · 5 m/s³ | 25 | 0 | 334.519 | 19264.310 | 4.999 | 51 | 85 |
| Lot D ter · 10 m/s³ | 25 | 0 | 307.556 | 19264.338 | 9.998 | 48 | 137 |

Les médianes de durée portent sur les configurations acceptées ; le calcul porte sur toutes. Le temps de calcul comprend construction, optimisation et validation de la route complète.

## Références, C15

| Liaison | Génération | Statut | Durée (s) | Vitesse max (m/s) | Accélération D4 max (m/s²) | Jerk D4 max (m/s³) | Calcul (ms) |
|---|---|---|---:|---:|---:|---:|---:|
| baikonour_kourou | Historique | accepted | 4566.194 | 4871.466 | 45.078 | 1.436 | — |
| baikonour_kourou | Lot C | accepted | 2030.921 | 13404.704 | 38.623 | 251.439 | — |
| baikonour_kourou | Lot D initial · 2,5 m/s³ | rejected | — | — | — | — | — |
| baikonour_kourou | Lot D initial · 5 m/s³ | rejected | — | — | — | — | — |
| baikonour_kourou | Lot D initial · 10 m/s³ | accepted | 54982.310 | 447.273 | 0.110 | 8.760 | — |
| baikonour_kourou | Lot D bis · 2,5 m/s³ | rejected | — | — | — | — | 4716 |
| baikonour_kourou | Lot D bis · 5 m/s³ | rejected | — | — | — | — | 7318 |
| baikonour_kourou | Lot D bis · 10 m/s³ | rejected | — | — | — | — | 8392 |
| baikonour_kourou | Lot D ter · 2,5 m/s³ | accepted | 1380.409 | 19259.526 | 49.040 | 2.500 | 87 |
| baikonour_kourou | Lot D ter · 5 m/s³ | accepted | 1358.679 | 19264.310 | 48.954 | 4.999 | 85 |
| baikonour_kourou | Lot D ter · 10 m/s³ | accepted | 1352.562 | 19264.338 | 48.955 | 9.998 | 85 |
| ceres_ahuna | Historique | accepted | 847.830 | 1024.876 | 45.238 | 6.121 | — |
| ceres_ahuna | Lot C | accepted | 463.208 | 3184.291 | 34.658 | 526.670 | — |
| ceres_ahuna | Lot D initial · 2,5 m/s³ | rejected | — | — | — | — | — |
| ceres_ahuna | Lot D initial · 5 m/s³ | accepted | 3635.616 | 358.533 | 0.578 | 4.905 | — |
| ceres_ahuna | Lot D initial · 10 m/s³ | accepted | 2951.280 | 435.633 | 0.763 | 8.553 | — |
| ceres_ahuna | Lot D bis · 2,5 m/s³ | accepted | 1381.968 | 608.743 | 10.315 | 2.500 | 2158 |
| ceres_ahuna | Lot D bis · 5 m/s³ | accepted | 1032.139 | 822.250 | 18.138 | 5.000 | 1595 |
| ceres_ahuna | Lot D bis · 10 m/s³ | accepted | 789.570 | 1013.129 | 31.124 | 10.000 | 1941 |
| ceres_ahuna | Lot D ter · 2,5 m/s³ | accepted | 386.416 | 3618.914 | 48.976 | 2.500 | 51 |
| ceres_ahuna | Lot D ter · 5 m/s³ | accepted | 346.828 | 3871.708 | 48.984 | 4.999 | 50 |
| ceres_ahuna | Lot D ter · 10 m/s³ | accepted | 324.263 | 4019.261 | 48.960 | 9.998 | 48 |

## Refus

- baikonour_kourou C01 lot_d_bis_2_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C01 lot_d_bis_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C01 lot_d_bis_10 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C02 lot_d_bis_2_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C02 lot_d_bis_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C02 lot_d_bis_10 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C05 lot_d_bis_2_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C05 lot_d_bis_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C05 lot_d_bis_10 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C10 lot_d_bis_2_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C10 lot_d_bis_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C10 lot_d_bis_10 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C15 lot_d_bis_2_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C15 lot_d_bis_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C15 lot_d_bis_10 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- shackleton_malapert C02 lot_d_bis_10 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- shackleton_malapert C05 lot_d_bis_2_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- shackleton_malapert C05 lot_d_bis_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- shackleton_malapert C05 lot_d_bis_10 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- shackleton_malapert C10 lot_d_bis_2_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- shackleton_malapert C15 lot_d_bis_2_5 : `travel_bad_acceleration` — numerical failure: no converged admissible candidate; not proof of physical infeasibility.
- baikonour_kourou C05 lot_d_2_5 : `travel_bad_time` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- baikonour_kourou C15 lot_d_2_5 : `travel_bad_time` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- baikonour_kourou C15 lot_d_5 : `travel_bad_time` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- ceres_ahuna C01 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- ceres_ahuna C02 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- ceres_ahuna C05 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- ceres_ahuna C10 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- ceres_ahuna C15 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- shackleton_malapert C01 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- shackleton_malapert C02 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- shackleton_malapert C05 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- shackleton_malapert C10 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.
- shackleton_malapert C15 lot_d_2_5 : `travel_bad_acceleration` — the requested jerk, acceleration, geometry and terminal constraints were not jointly admissible for this profile.

## Intégration au noyau de production : conditions

- Validation des résultats par JF.
- Le code d'erreur `travel_budget_exceeded` est à ajouter à la section 3.8 de la spécification.
- Le solveur utilise des flottants : le déterminisme est vérifié sur une même cible, pas entre architectures.

## Fichiers

- `lot-d-summary.csv` : indicateurs de toutes les variantes (versionné).
- `lot-d-results.json` : métadonnées et mesures complètes (versionné).
- `lot-d-samples.csv` : échantillons bruts (non versionné, régénérable).
- `sweep-25-configurations.png` : durée, jerk et vitesse sur les 25 couples.
- `limiteur-actif.png` : contrainte active des profils D ter, Cérès → Ahuna.
- Les autres PNG : courbes Cérès → Ahuna.
