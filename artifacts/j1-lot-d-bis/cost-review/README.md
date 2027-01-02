# J1 D4 bis — coût du solveur et matrice

La matrice complète contient 5 scénarios × 5 altitudes, avec les variantes historique, Lot C et D bis aux jerks 2,5, 5 et 10 m/s³. `../lot-d-bis-summary.csv` porte les durées de vol et le temps de calcul mural par variante D bis ; `../lot-d-bis-results.json` conserve les diagnostics complets. Les courbes sont dans `../*.png`. Les échantillons détaillés restent dans `../lot-d-bis-samples.csv` local.

Sur 125 lignes, les 25 références historiques et les 25 variantes Lot C sont acceptées. D bis accepte 10/25 cas à 2,5 m/s³, 19/25 à 5 m/s³ et 17/25 à 10 m/s³. Toutes les lignes D bis, y compris les refus, ont un temps de calcul mesuré.

## Cérès → Ahuna, C15, temps ×1

| Variante | Vol (s) | Calcul (s) | Vitesse maximale (m/s) | Accélération D4 maximale (m/s²) | Jerk D4 maximal (m/s³) |
|---|---:|---:|---:|---:|---:|
| Historique | 847,830 | non mesuré | 1 024,88 | 45,238 | 6,121 |
| Lot C | 463,207 | non mesuré | 3 184,29 | 34,658 | 526,670 |
| D bis, jerk 2,5 | refus | 0,192 | — | — | — |
| D bis, jerk 5 | 1 037,702 | 1,598 | 830,34 | 18,138 | 5,000 |
| D bis, jerk 10 | 785,633 | 1,160 | 1 113,99 | 31,124 | 10,000 |

## Coût mesuré à C15

La trace facultative est activée par `SILLAGE_D4_COST_TRACE=1`. `cost-summary.json` compte les itérations, constructions, validations, nœuds et phases. Elle provient du binaire release. Le temps de calcul mural du CSV englobe la création du plan et sa validation, y compris les refus.

| Scénario, jerk | Itérations | Constructions | Nœuds / phases max | Construction cumulée (ms) | Validation cumulée (ms) | Calcul mural (ms) |
|---|---:|---:|---:|---:|---:|---:|
| Cérès → Ahuna, 5 | 24 | 80 | 7 309 / 1 008 | 405 | 1 190 | 1 598 |
| Cérès → Ahuna, 10 | 21 | 74 | 7 309 / 1 008 | 355 | 779 | 1 160 |
| Baïkonour → Kourou, 2,5 | 48 | 106 | 7 309 / 9 296 | 2 702 | 1 981 | 4 768 |
| Baïkonour → Kourou, 5 | 48 | 124 | 7 309 / 11 072 | 3 119 | 4 302 | 7 503 |
| Baïkonour → Kourou, 10 | 48 | 137 | 7 309 / 10 938 | 3 532 | 4 812 | 8 504 |

Le coût dominant à Baïkonour vient des reconstructions et contrôles répétés jusqu'au plafond de 48 itérations. La vérification à 10 ms a coûté 2,5 à 3,2 s pour certains candidats de plus de 26 000 s de vol, alors que leur construction prenait environ 0,2 à 0,4 s. Le pas de 10 ms est réservé au diagnostic expérimental ; la construction courante du serveur n'utilise pas ce module XYZ expérimental.

La garde de durée du diagnostic est maintenant active dans le binaire release, comme dans les tests. Les contrôles sont progressivement affinés de 10 s à 1 s, 100 ms et enfin 10 ms. Le plan est réutilisé entre ces contrôles, et les calculs de vitesse atteignable qui ne peuvent pas resserrer un plafond local sont évités. Ces changements réduisent le coût du recalcul et évitent qu'un candidat hors budget de diagnostic soit échantillonné indéfiniment.

Les trois variantes D bis C15 de Baïkonour → Kourou restent refusées après 48 itérations. Cela établit un échec de convergence du solveur actuel, pas une impossibilité physique. Un essai ajoutant quatre contraintes par passe a aussi échoué et n'a pas été conservé, car il ralentissait simultanément plusieurs endroits du parcours. Les valeurs de vitesse et les trajectoires D bis déjà acceptées n'ont pas été changées par cet essai.

Une trace complémentaire avec 128 itérations confirme que relever simplement la borne ne résout pas la convergence : les trois variantes restent refusées. Pour le jerk 10, après une baisse jusqu'à 10,17 m/s³ à l'itération 110, de nouvelles contraintes locales font remonter le maximum mesuré vers 128 m/s³ à l'itération 111, puis 93,13 m/s³ à l'itération 128. L'accélération reste alors à 11,46 m/s² pour une limite de 49,05 m/s². La borne initiale de 48 itérations a donc été conservée. Le couplage entre plafonds de vitesse locaux et jerk reste à corriger ; aucune trajectoire refusée n'est présentée comme physiquement impossible.

Deux erreurs Clippy existantes ont été corrigées : conversion décimale de la vitesse de profil en unités entières dans `server/navigation.rs`, et alias explicite du cache de diagnostics dans `server/service.rs`. Le contrôle ciblé Clippy passe. Le contrôle intermédiaire complet signale encore des lints dans le binaire serveur, ses tests et le calibrateur, hors de ces deux corrections.
