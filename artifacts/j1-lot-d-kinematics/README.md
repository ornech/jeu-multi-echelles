# J1 Lot D — progressivité D4 et préparation D5–D8

Mesures calculées par le noyau Rust. Le balayage utilise cinq scénarios, cinq contours et les variantes historique, Lot C, puis Lot D à 2,5, 5 et 10 m/s³.
Les maxima D4 de position, vitesse, accélération et jerk sont validés au pas interne de 10 ms pour les profils Lot D; les CSV de courbes restent échantillonnés selon `--sample-step-ms`.

- Scénarios : 5
- Configurations acceptées : 112
- Configurations refusées par le noyau ou les bornes : 13
- Cadence CSV : 5000 ms
- Temps : ×1
- Aucun profil terminal D5–D8 n’est fixé par ce jalon.

## Résultats agrégés

| Génération | Acceptées | Refusées | Durée médiane (s) | Vitesse maximale (m/s) | Jerk D4 maximal interne (m/s³) |
|---|---:|---:|---:|---:|---:|
| Historique | 25 | 0 | 1189.718 | 4871.466 | 14.959 |
| Lot C | 25 | 0 | 406.084 | 13404.704 | 619.561 |
| Lot D · 2,5 m/s³ | 13 | 12 | 9204.755 | 926.333 | 2.441 |
| Lot D · 5 m/s³ | 24 | 1 | 4543.588 | 1058.446 | 4.948 |
| Lot D · 10 m/s³ | 25 | 0 | 3156.969 | 1700.863 | 9.726 |

Les médianes Lot D portent uniquement sur les configurations acceptées. Aucune configuration refusée n’est remplacée. Les profils refusés à Cérès → Ahuna et Shackleton → Malapert sont tous à 2,5 m/s³; Baïkonour → Kourou refuse C05 à 2,5 m/s³ et C15 à 2,5/5 m/s³.
Sur les routes Lot D acceptées, les maxima mesurés sont : accélération nette D4 0.763 m/s², tangentielle 0.675 m/s², normale 0.507 m/s² et jerk 9.726 m/s³. Ces valeurs sont très inférieures aux limites 49,05 / 24,525 / 24,525 m/s²; le profil reste donc très conservateur et augmente fortement les durées.
La distance de contour mesurée reste constante pour Lot C et les profils Lot D acceptés. Les ralentissements intermédiaires sont consignés dans `intermediate_speed_reductions`; les phases et contraintes actives figurent dans les échantillons. Le bilan ne leur attribue pas une cause détaillée lorsqu’aucune transition dédiée n’existe dans la sortie du noyau.

## Refus

- baikonour_kourou C05 lot_d_2_5: travel_bad_time.
- baikonour_kourou C15 lot_d_2_5: travel_bad_time.
- baikonour_kourou C15 lot_d_5: travel_bad_time.
- ceres_ahuna C01 lot_d_2_5: travel_bad_acceleration.
- ceres_ahuna C02 lot_d_2_5: travel_bad_acceleration.
- ceres_ahuna C05 lot_d_2_5: travel_bad_acceleration.
- ceres_ahuna C10 lot_d_2_5: travel_bad_acceleration.
- ceres_ahuna C15 lot_d_2_5: travel_bad_acceleration.
- shackleton_malapert C01 lot_d_2_5: travel_bad_acceleration.
- shackleton_malapert C02 lot_d_2_5: travel_bad_acceleration.
- shackleton_malapert C05 lot_d_2_5: travel_bad_acceleration.
- shackleton_malapert C10 lot_d_2_5: travel_bad_acceleration.
- shackleton_malapert C15 lot_d_2_5: travel_bad_acceleration.

## Fichiers

- `lot-d-summary.csv`: indicateurs pour toutes les variantes et configurations.
- `lot-d-samples.csv`: échantillons physiques du noyau; une cellule vide signifie que la distance restante n’est pas disponible pour la génération historique.
- `lot-d-results.json`: métadonnées et mesures complètes.
- `sweep-25-configurations.png`: durée, jerk et vitesse sur les 25 couples scénario/contour.
- Les autres PNG superposent historique, Lot C et les profils Lot D pour Cérès → Ahuna, dont vitesses, altitudes, accélérations et attitude de guidage.

La réduction de vitesse est pilotée par une recherche de durée dans le profil D4 et validée contre le jerk mesuré. Aucun plafond de vitesse indépendant n’est ajouté; une route qui ne satisfait pas ses contraintes est inscrite comme refusée.
