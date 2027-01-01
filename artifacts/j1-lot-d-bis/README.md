# J1 Lot D bis — planificateur cinématique D4

Mesures calculées par le noyau Rust. Les 25 couples scénario/contour sont comparés entre historique, Lot C, Lot D initial et Lot D bis aux jerks 2,5, 5 et 10 m/s³.
Les maxima D4 de position, vitesse, accélération et jerk sont validés au pas interne de 10 ms pour les profils Lot D; les CSV de courbes restent échantillonnés selon `--sample-step-ms`.

- Scénarios : 5
- Configurations acceptées : 158
- Configurations refusées par le noyau ou les bornes : 42
- Cadence CSV : 5000 ms
- Temps : ×1
- Référence temporelle : ×1.

## Résultats agrégés

| Génération | Acceptées | Refusées | Durée médiane (s) | Vitesse maximale (m/s) | Jerk D4 maximal interne (m/s³) |
|---|---:|---:|---:|---:|---:|
| Historique | 25 | 0 | 1189.718 | 4871.466 | 14.959 |
| Lot C | 25 | 0 | 418.985 | 13404.704 | 607.720 |
| Lot D initial · 2,5 m/s³ | 13 | 12 | 9204.755 | 926.333 | 2.441 |
| Lot D initial · 5 m/s³ | 24 | 1 | 4543.588 | 1058.446 | 4.948 |
| Lot D initial · 10 m/s³ | 25 | 0 | 3156.969 | 1700.863 | 9.726 |
| Lot D bis · 2,5 m/s³ | 10 | 15 | 1396.186 | 646.853 | 2.500 |
| Lot D bis · 5 m/s³ | 19 | 6 | 852.687 | 923.999 | 5.000 |
| Lot D bis · 10 m/s³ | 17 | 8 | 770.442 | 1271.860 | 10.000 |

Les médianes portent uniquement sur les configurations acceptées. Aucune configuration refusée n’est remplacée.
Sur les routes Lot D bis acceptées, les maxima mesurés sont : accélération nette D4 47.966 m/s², tangentielle 47.983 m/s², normale 25.600 m/s² et jerk 10.000 m/s³.
Cérès → Ahuna C15, jerk demandé 10 m/s³ : 785.633 s, vitesse max 1113.990 m/s, accélération tangentielle max 31.141 m/s², accélération D4 totale max 31.124 m/s², jerk vectoriel max 10.000 m/s³, freinage terminal 58.233 s. Cible <600 s : non atteinte.
Le planificateur D bis autorise l’accélération tangentielle jusqu’à la capacité physique totale et borne localement la vitesse par la courbure. Il n’applique pas de plafond global de vitesse. Le jerk tangent est ajusté par segment lorsque le jerk vectoriel mesuré dépasse la limite. Les valeurs effectives par jambe sont enregistrées dans le JSON et le CSV de synthèse.
Le freinage vers l’installation terminale est propagé en amont depuis la contrainte d’amarrage. Les autres limitations sont l’enveloppe locale de courbure, le jerk vectoriel et la capacité physique de poussée. Les échantillons conservent la contrainte active. Les temps d’exposition du graphique sont estimés à la cadence CSV et non issus des durées exactes internes.
Les refus `travel_bad_acceleration` incluent les échecs de convergence après 48 itérations ; ils ne démontrent pas à eux seuls une impossibilité physique. Le noyau ne fournit pas encore une cause plus précise.

## Refus

- ahuna_ceres: 1 configuration(s) refusée(s).
- baikonour_kourou: 18 configuration(s) refusée(s).
- ceres_ahuna: 10 configuration(s) refusée(s).
- shackleton_malapert: 13 configuration(s) refusée(s).

- ceres_ahuna C01 lot_d_bis_2_5: travel_bad_acceleration.
- ceres_ahuna C02 lot_d_bis_2_5: travel_bad_acceleration.
- ceres_ahuna C05 lot_d_bis_2_5: travel_bad_acceleration.
- ceres_ahuna C10 lot_d_bis_2_5: travel_bad_acceleration.
- ceres_ahuna C15 lot_d_bis_2_5: travel_bad_acceleration.
- ahuna_ceres C10 lot_d_bis_10: physical_acceptance_failed.
- baikonour_kourou C01 lot_d_bis_2_5: travel_bad_acceleration.
- baikonour_kourou C01 lot_d_bis_5: travel_bad_acceleration.
- baikonour_kourou C01 lot_d_bis_10: travel_bad_acceleration.
- baikonour_kourou C02 lot_d_bis_2_5: travel_bad_acceleration.
- baikonour_kourou C02 lot_d_bis_5: travel_bad_acceleration.
- baikonour_kourou C02 lot_d_bis_10: travel_bad_acceleration.
- baikonour_kourou C05 lot_d_bis_2_5: travel_bad_acceleration.
- baikonour_kourou C05 lot_d_bis_5: travel_bad_acceleration.
- baikonour_kourou C05 lot_d_bis_10: travel_bad_acceleration.
- baikonour_kourou C10 lot_d_bis_2_5: travel_bad_acceleration.
- baikonour_kourou C10 lot_d_bis_5: travel_bad_acceleration.
- baikonour_kourou C10 lot_d_bis_10: travel_bad_acceleration.
- baikonour_kourou C15 lot_d_bis_2_5: travel_bad_acceleration.
- baikonour_kourou C15 lot_d_bis_5: travel_bad_acceleration.
- baikonour_kourou C15 lot_d_bis_10: travel_bad_acceleration.
- shackleton_malapert C01 lot_d_bis_2_5: travel_bad_acceleration.
- shackleton_malapert C02 lot_d_bis_2_5: travel_bad_acceleration.
- shackleton_malapert C02 lot_d_bis_10: travel_bad_acceleration.
- shackleton_malapert C05 lot_d_bis_2_5: travel_bad_acceleration.
- shackleton_malapert C05 lot_d_bis_5: travel_bad_acceleration.
- shackleton_malapert C05 lot_d_bis_10: travel_bad_acceleration.
- shackleton_malapert C10 lot_d_bis_2_5: travel_bad_acceleration.
- shackleton_malapert C15 lot_d_bis_2_5: travel_bad_acceleration.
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

- `lot-d-bis-summary.csv`: indicateurs pour toutes les variantes et configurations.
- `lot-d-bis-samples.csv`: échantillons physiques du noyau, incluant la contrainte active, quaternion et vecteurs angulaires.
- `lot-d-bis-results.json`: métadonnées et mesures complètes.
- `sweep-25-configurations.png`: durée, jerk et vitesse sur les 25 couples scénario/contour.
- `duree-par-phase.png`: comparaison des durées D1 à D4 à Cérès → Ahuna.
- `limiteur-actif.png`: limiteur déclaré par les échantillons D4; cadence identique aux CSV.
- Les autres PNG superposent historique, Lot C et les profils Lot D pour Cérès → Ahuna, dont vitesses, altitudes, accélérations et attitude de guidage.

Le planificateur utilise l'enveloppe locale de courbure et de jerk ainsi que la propagation avant/arrière des contraintes de freinage. Il n'applique ni facteur global de vitesse ni plafond permanent de vitesse. Le jerk tangent est réglé segment par segment à partir du maximum vectoriel observé au pas de 10 ms. Le freinage est anticipé vers les contraintes identifiées, dont l'amarrage terminal. Les temps d'exposition du limiteur sont estimés à la cadence des échantillons CSV (`sample-step-ms`), non calculés à partir des durées internes des phases.
