# Décision : comètes et Pluton dans l'export astronomique

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Origine** : choix de JF du 2026-11-28 (deux questions fermées) ; rédaction de Claude
- **Modifie** : `2026-11-28-complements-de-l-export-astronomique.md` (§3 : nature des géocroiseurs retenus ; §7 : point ouvert sur Pluton), à l'acceptation
- **Concerne** : `specs/noyau/import-astronomique.md`
- **Raison du changement** : la copie datée des petits corps montre des comètes parmi les géocroiseurs, et le point sur Pluton bloque la spécification d'import.

## Constats

Copie datée téléchargée par JF le 2026-11-28 [@jplsbdbqueryapi] :

- les 422 géocroiseurs comprennent 403 astéroïdes et 19 comètes ;
- Pluton figure parmi les transneptuniens, sans diamètre, albédo ni paramètre gravitationnel ; son orbite y est datée de juillet 2016.

## Décision

1. **Comètes** (choix de JF) : les 19 comètes sont conservées, avec le type « comète ».
2. **Pluton** (choix de JF) : son orbite vient de `de440s.bsp` et son rayon de `pck00011.tpc` [@naifgenerickernels]. Pluton n'est pas repris une seconde fois de la base des petits corps.
3. **Conséquences du point 2** (proposition de Claude) : la rotation vient aussi de `pck00011.tpc` ; l'orbite est celle du barycentre du système, sous la simplification existante `planet_at_system_barycentre` ; le paramètre gravitationnel de Pluton seul reste absent, ces fichiers étant lus pour celui du système.

## Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| le nombre de géocroiseurs de la décision reste juste | un type et un terme de glossaire en plus |
| comètes connues visibles | certaines orbites datent d'époques anciennes : positions peu fidèles loin de cette époque |
| Pluton daté comme les planètes, sans fichier supplémentaire | cas particulier dans l'outil ; orbite du barycentre Pluton-Charon |

## Conséquences

- Aucun code ni aucune donnée n'est ajouté par cette décision.
- Le terme « comète » est ajouté au glossaire avant le code.
- À l'acceptation, la ligne Statut de la décision modifiée renvoie à ce fichier.
