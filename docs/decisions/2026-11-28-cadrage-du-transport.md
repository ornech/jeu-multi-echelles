# Décision : cadrage du transport de marchandises, positions orbitales d'abord

- **Date** : 2026-11-28
- **Statut** : proposée
- **Concerne** : `docs/feuille-de-route.md` (module en cours) ; `specs/noyau/catalogue-des-vaisseaux.md` ; `2026-11-27-minimum-vital-des-stations.md` (proposée) ; `specs/cas-usage/C12-navigation-et-objets-mobiles.md`
- **Origine** : réponses de JF du 2026-11-28 à quatre questions fermées ; rédaction de Claude

## 1. Choix de JF

| Point | Choix |
| --- | --- |
| carburant | compté dès la première version ; le plein vient d'une réserve provisoire, sans limite ni prix |
| soute | caissons standardisés |
| durée d'un trajet | calculée à partir des positions orbitales des corps |
| origine des marchandises | une seconde station complète : habitants, marché et production, avec un surplus à exporter |

## 2. Conséquences

1. Le module des **positions orbitales** passe avant le transport : le déclencheur de ce sujet dans la feuille de route est atteint. Le transport, puis le minimum vital, attendent ce module.
2. Le noyau interdit l'arithmétique flottante (`specs/noyau/outillage-du-depot.md`, SD-I3) : le calcul déterministe des positions est à écrire en entiers ou en virgule fixe. Celui de la carte, en flottants, n'est pas réutilisable tel quel.
3. La consommation de carburant est écrite sous sa forme définitive ; seul le plein vient d'une source provisoire, à remplacer quand le carburant devient un bien du marché.
4. Les caissons ouvrent la vue « cargaison » du modèle de données, à établir par questions fermées.
5. Chaque station doit être rattachée à un corps ou à une orbite : le monde de référence ne donne aujourd'hui aucune position.

## 3. Calibrage du vaisseau (proposition de Claude)

Un seul vaisseau témoin, `light_freighter`. Seules les propriétés que le transport lit reçoivent une valeur : masse, charge en caissons, poussée, vitesse d'éjection, capacité de carburant. Le catalogue n'a aucun module de réservoir. Les valeurs sont calculées dans un brouillon hors dépôt, ajustées avec JF, puis écrites dans la spécification avant le catalogue.

## 4. Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| les durées sont d'emblée sous leur forme définitive et suivent le mouvement des corps | un module lourd précède le transport |
| un carburant compté permet de calibrer réservoir et propulsion | tant qu'il est gratuit, le régime rapide domine |
| les caissons peuvent être saisis, volés ou inspectés | plus d'objets à compter ; caissons partiellement pleins à régler |
| échanges et pénuries possibles des deux côtés | deux stations à équilibrer |

## 5. Questions ouvertes

| Sujet | Reste à décider |
| --- | --- |
| positions | corps concernés, modèle de calcul et précision (C12, Q1 et Q3) ; format des orbites transmises au noyau |
| caissons | capacité, nombre par soute, remplissage partiel, identité d'un caisson |
| seconde station | emplacement, population, biens produits |
| carburant | valeurs de consommation et de réservoir |
| départs | qui décide d'un voyage et selon quoi |

Aucun code n'est écrit par cette décision.
