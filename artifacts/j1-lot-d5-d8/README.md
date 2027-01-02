# J1 D5–D8 — arrivée au quai

Mesures calculées par le noyau Rust, au temps ×1, avec les valeurs choisies par JF le 2027-01-02 : 3 km en 30 s, arrêt à 3 m pendant 2 s, contact à 0,5 m, 0,1 m/s et 1° près. Jerk de 2,5 m/s³, accélération maximale de 49,05 m/s². Prototype expérimental.

Les 25 configurations sur 25 sont acceptées ; D1–D3 sont inchangés. La colonne « D ter » est le même trajet avec un arrêt complet 30 m au-dessus du quai, sans D5–D8. Accélération et jerk sont les maxima de D4 et D5.

| Liaison | Contour | D ter (s) | Avec D5–D8 (s) | D5 (s) | D6 (s) | D7 (s) | D8 (s) | Accélération (m/s²) | Jerk (m/s³) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ceres_ahuna | C01 | 312.8 | 309.9 | 45.3 | 30.0 | 2.0 | 3.5 | 48.96 | 2.498 |
| ceres_ahuna | C02 | 317.9 | 309.5 | 48.5 | 30.0 | 2.0 | 3.5 | 48.96 | 2.497 |
| ceres_ahuna | C05 | 307.5 | 314.2 | 64.4 | 30.0 | 2.0 | 3.5 | 48.95 | 2.497 |
| ceres_ahuna | C10 | 358.3 | 372.0 | 80.6 | 30.0 | 2.0 | 3.5 | 48.95 | 2.496 |
| ceres_ahuna | C15 | 386.4 | 401.9 | 93.2 | 30.0 | 2.0 | 3.5 | 48.97 | 2.497 |
| ahuna_ceres | C01 | 311.4 | 308.8 | 45.4 | 30.0 | 2.0 | 3.5 | 48.96 | 2.498 |
| ahuna_ceres | C02 | 316.6 | 308.4 | 48.6 | 30.0 | 2.0 | 3.5 | 48.96 | 2.497 |
| ahuna_ceres | C05 | 306.1 | 312.7 | 64.5 | 30.0 | 2.0 | 3.5 | 48.96 | 2.497 |
| ahuna_ceres | C10 | 357.0 | 370.8 | 80.6 | 30.0 | 2.0 | 3.5 | 48.97 | 2.496 |
| ahuna_ceres | C15 | 385.2 | 400.7 | 93.2 | 30.0 | 2.0 | 3.5 | 48.97 | 2.497 |
| ahuna_occator | C01 | 367.4 | 375.0 | 59.0 | 30.0 | 2.0 | 3.5 | 48.97 | 2.497 |
| ahuna_occator | C02 | 377.6 | 373.6 | 59.9 | 30.0 | 2.0 | 3.5 | 48.96 | 2.497 |
| ahuna_occator | C05 | 381.5 | 375.2 | 68.2 | 30.0 | 2.0 | 3.5 | 48.97 | 2.497 |
| ahuna_occator | C10 | 394.1 | 400.9 | 84.6 | 30.0 | 2.0 | 3.5 | 48.97 | 2.497 |
| ahuna_occator | C15 | 427.8 | 439.0 | 96.1 | 30.0 | 2.0 | 3.5 | 48.97 | 2.496 |
| baikonour_kourou | C01 | 1225.4 | 1246.6 | 243.4 | 30.0 | 2.0 | 3.5 | 49.02 | 2.495 |
| baikonour_kourou | C02 | 1223.6 | 1245.1 | 246.4 | 30.0 | 2.0 | 3.5 | 48.97 | 2.495 |
| baikonour_kourou | C05 | 1242.9 | 1243.0 | 260.3 | 30.0 | 2.0 | 3.5 | 48.98 | 2.495 |
| baikonour_kourou | C10 | 1292.8 | 1285.6 | 293.8 | 30.0 | 2.0 | 3.5 | 48.97 | 2.494 |
| baikonour_kourou | C15 | 1380.4 | 1375.0 | 331.0 | 30.0 | 2.0 | 3.5 | 48.95 | 2.494 |
| shackleton_malapert | C01 | 235.0 | 248.7 | 50.7 | 30.0 | 2.0 | 3.5 | 48.96 | 2.498 |
| shackleton_malapert | C02 | 266.5 | 283.3 | 68.1 | 30.0 | 2.0 | 3.5 | 48.96 | 2.498 |
| shackleton_malapert | C05 | 329.3 | 347.8 | 98.8 | 30.0 | 2.0 | 3.5 | 48.97 | 2.499 |
| shackleton_malapert | C10 | 401.5 | 420.6 | 133.2 | 30.0 | 2.0 | 3.5 | 48.96 | 2.499 |
| shackleton_malapert | C15 | 457.2 | 476.8 | 159.9 | 30.0 | 2.0 | 3.5 | 48.97 | 2.498 |

Pour refaire les mesures d'une liaison :

```
cargo run --release -p navigation_calibrator -- --native-d4-lot-d --sample-step-ms 5000 --scenario ceres_ahuna --output /tmp/lot-d5-d8
```

Les échantillons complets ne sont pas versionnés.
