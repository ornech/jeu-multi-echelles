# J1 — Lot C : cinématique XYZ du transit

## Résultat

Le calibrateur a recalculé les 25 configurations du lot B en D4 historique et corrigé, soit **50 trajectoires**. Le noyau Rust a construit et échantillonné les trajectoires ; Godot n’intervient pas dans ces résultats. Les comparaisons utilisent les mêmes départs, destinations, instants, dégagements et conditions D1–D3. Le contrôle automatique vérifie l’égalité des échantillons D1–D3 entre variantes, les positions terminales, la vitesse relative finale et la limite d’accélération de 49,05 m/s².

Commande reproductible, depuis le worktree `j5-telemetry` :

```bash
cargo run -p navigation_calibrator -- \
  --native-d4-comparison --data . \
  --output artifacts/j1-lot-c-kinematics \
  --departure-ms 1926840000 \
  --acceleration-mm-s2 49050 \
  --sample-step-ms 1000
python3 tools/plot_j1_lot_c.py --input artifacts/j1-lot-c-kinematics
```

Les mesures portent sur Cérès → Ahuna, Ahuna → Cérès, Ahuna → Occator, Baïkonour → Kourou et Shackleton → Malapert, aux contours C01, C02, C05, C10 et C15. Le facteur est ×1. Le CSV détaillé est échantillonné chaque seconde ; les maxima de jerk proviennent du pas interne demandé au diagnostic et sont exportés avec leur horodatage.

## Ce qui a changé dans D4

La trajectoire historique attribuait le temps par segment spline et ne maintenait pas le rayon demandé entre ses points de contrôle. Pour Cérès → Ahuna C15, le contour mesuré variait de **10 859 m**. La nouvelle géométrie sépare la direction de la courbe et son rayon, puis impose le rayon demandé pendant le contournement. Sa paramétrisation temporelle est calculée séparément.

Le profil corrigé planifie la vitesse au carré le long de la distance. Il borne la vitesse par la courbure et l’accélération normale disponible, puis applique des passes avant/arrière pour l’accélération tangentielle et les conditions terminales. Les baisses intermédiaires sont étiquetées `curvature`; la décélération finale est étiquetée `terminal_braking` puis `terminal_conditions`. La durée de freinage publiée commence au premier échantillon de décélération attribué à cette enveloppe terminale, et non au seul début du segment final d’amarrage.

Les raccordements quintiques incluent maintenant le terme quadratique correspondant à leur accélération initiale. Un test dédié vérifie la continuité de position, vitesse et accélération. Le calcul conserve la géométrie tridimensionnelle native du noyau ; aucune déformation graphique n’est appliquée.

## Comparaison — Cérès → Ahuna, C15

| Mesure | D4 historique | D4 corrigé |
|---|---:|---:|
| Durée (réelle = simulée) | 545,387 s | 441,185 s |
| Longueur | 504,704 m | 508,041 m |
| Vitesse relative maximale | 1 527,23 m/s | 3 051,36 m/s |
| Accélération nette maximale | 45,239 m/s² | 34,593 m/s² |
| Variation du contour pendant D4 | 10 859,109 m | 4,7×10⁻¹⁰ m |
| Début du freinage terminal planifié | non identifié dans l’ancien profil | 356,7 s |
| Durée depuis ce freinage jusqu’à l’arrivée | non identifiée | 84,485 s |
| Ralentissements intermédiaires | 0 détecté | 2, chacun lié à la courbure |
| Jerk maximal D4 | 5,980 m/s³ | 590,335 m/s³ à 356,7 s |

Le gain de durée n’est pas une cible imposée. Il découle du changement de profil. La vitesse corrigée plus élevée mérite une observation de calibration : la contrainte T3 est respectée, mais aucune vitesse maximale indépendante n’est modélisée dans ce lot.

Sur les 25 résultats corrigés, les accélérations maximales observées vont de **34,52 à 40,09 m/s²**, sous la limite T3. Le contour corrigé reste à la hauteur demandée à l’erreur numérique près (écart maximal inférieur à 6 nm). Les résultats détaillés, y compris les erreurs terminales, vitesses signées, heures de freinage et comptage des ralentissements, figurent dans `comparison-summary.csv` et `comparison-results.json`.

## Attitude et interprétation

Le tangage historique proche de −65° provenait de la décomposition Euler inertielle/globale employée dans certaines vues, et ne représente pas un angle de tangage relatif à l’horizon local. Le diagnostic Lot C conserve les quaternions et calcule tangage, roulis et cap dans un repère local défini par la verticale radiale et l’axe de rotation du corps. Ces angles décrivent l’attitude de guidage calculée ; ils ne constituent pas une dynamique rotationnelle indépendante du vaisseau.

La limite angulaire observée de 30°/s est celle appliquée par le guidage quaternion `attitude_step`, avec une accélération angulaire maximale de 15°/s². Elle n’est pas une mesure d’attitude physique indépendante. Les trajectoires historiques et corrigées gardent cette même logique.

## Anomalie résiduelle à traiter

La trajectoire corrigée respecte la borne d’accélération et les raccordements testés, mais son changement de régime près du freinage peut encore être trop abrupt : Cérès → Ahuna C15 présente 590,3 m/s³ de jerk mesuré. Aucun plafond de jerk n’avait été défini, donc ce résultat n’est pas classé comme dépassement d’une limite contractuelle ; il reste toutefois un signal concret à examiner avant de qualifier la manœuvre de progressive. Le Lot C ne prétend pas résoudre la dynamique rotationnelle complète, les obstacles ou le terrain, la consommation, ni les conditions détaillées d’amarrage réservées aux travaux suivants.

## Fichiers

- `comparison-summary.csv` — une ligne par trajectoire et variante.
- `comparison-samples.csv` — positions, vitesses, accélérations, jerk, phases, contraintes, quaternions et angles locaux échantillonnés.
- `comparison-results.json` — résultats machine lisibles et provenance. `source_commit` identifie HEAD au lancement ; `source_tree_state` précise que le worktree peut contenir les changements Lot C non encore committés.
- Dix graphiques : altitude, vitesse au sol, accélération totale/tangentielle/normale, jerk, attitude locale, vitesse angulaire, distance restante et phases/freinage. Les courbes principales sont Cérès → Ahuna, toutes les hauteurs de contour, historique en tirets et corrigé en trait plein.

Les graphes sont dérivés du CSV à 1 s et ne remplacent pas les maxima calculés à la cadence interne. Aucun résultat de consommation, de relief ou d’obstacle n’est produit : ces effets ne sont pas modélisés dans ces trajectoires.
