# Calibrage provisoire des autres classes de vaisseaux

- Statut : **validé par JF le 2026-12-02** ; mise au catalogue provisoire, vérifications et équipements de mission à compléter
- Date : 2026-12-02
- Porte visée : G3
- Origine : demande de JF de définir les onze fiches manquantes
- Cadre : `specs/noyau/classes-du-monde-de-depart.md`, `specs/noyau/gamme-de-propulsion.md`, `specs/noyau/calibrage-polo.md` et `specs/noyau/classes-et-prereglages.md`

## 1. Portée

Définir une base provisoire pour les onze classes autres que Polo. Les rôles, les modèles et les nombres de propulseurs sont ceux déjà validés dans les deux premières spécifications citées ; ils ne sont pas redéfinis ici.

Les valeurs nouvelles sont des **CHOIX FICTIFS validés par JF**, sans source et provisoires. Leur extrapolation ne démontre ni l'aptitude à la mission, ni la faisabilité des réacteurs et radiateurs, ni l'autonomie. Une fiche de catalogue ne remplace pas l'équipement d'un vaisseau existant.

## 2. Caractéristiques de classe

Les dimensions, masses de coque, équipages et nombres de caissons validés figurent dans les fiches de `data/catalogue/vaisseaux/`. La masse de coque exclut les systèmes embarqués et modules. Le nombre de caissons est une limite de classe, pas une masse de cargaison garantie. L'équipage prévu n'est pas une capacité de passagers.

Ce premier gabarit prend une coque du Polo multipliée par le rapport entre la puissance idéale de propulsion de la classe et celle du Polo. Les dimensions et les effectifs sont des choix distincts, arrondis pour disposer d'un plan provisoire ; ils ne résultent pas d'une loi d'échelle. En particulier, l'occupation des espaces et la résistance des coques ne sont pas démontrées.

## 3. Plan et emplacements

Pour chaque classe, le plan provisoire reprend celui du Polo en multipliant toutes les coordonnées et dimensions des pièces et des portes par le rapport entier entre les longueurs des deux classes. Les dix catégories du Polo sont présentes et les quatre places de module sont conservées. Ce plan représente un seul pont, pas l'intégralité des volumes du vaisseau ; la géométrie des installations et les circulations restent à vérifier.

Chaque classe offre quatre emplacements de propulseur, quatre de réacteur, deux de réservoir, quatre de générateur et quatre de radiateur. Elle offre aussi un emplacement de chaque autre sorte présente dans la fiche du Polo. Les emplacements ne garantissent pas que les systèmes correspondants sont définis ou compatibles.

## 4. Préréglages

Chaque propulseur validé est accompagné d'un réacteur, d'un générateur et d'un radiateur. Les masses de réacteur et de générateur extrapolent linéairement les masses du Polo suivant la puissance totale du bilan idéal. Les puissances et masses indicatives des radiateurs sont celles de `specs/noyau/gamme-de-propulsion.md`, par propulseur.

Le plein de matière de propulsion et la masse du réservoir vide reprennent provisoirement les rapports du Polo, multipliés par le rapport entre la poussée totale de la classe et celle du Polo. Les masses et capacités retenues figurent dans les fiches de `data/catalogue/equipements/` ; les préréglages figurent dans `data/catalogue/prereglages/`.

Pour le reste du socle, le point de départ retenu est celui du préréglage Polo : un recycleur, une antenne, un calculateur de vol, une commande de sas, une soute et une infirmerie. Ces fiches ne déclarent pas les capacités nécessaires pour démontrer qu'elles conviennent aux équipages ou aux cargaisons envisagés.

### Contrôle de poussée illustratif

Pour contrôler les ordres de grandeur, supposer les équipements ci-dessus montés, le réservoir plein, tous les caissons chargés à la capacité du module de soute du Polo et chaque membre de l'équipage maximal pesant avec ses effets autant que dans le bilan du Polo. Aucune réserve supplémentaire, cargaison remorquée ni masse d'équipement de mission n'est ajoutée : ce n'est pas une masse maximale certifiée.

Dans cette hypothèse, l'accélération initiale à pleine poussée va d'environ **0,36 g** pour Hypatie à **1,13 g** pour Copernic. Cassini, Jackson, Terechkova et Copernic dépassent 1 g à pleine poussée et devraient réduire leur poussée conformément à la limite du cadre. Ces résultats ne démontrent ni la capacité réelle des soutes ni celle du support de vie.

## 5. Limites avant application

- Les valeurs ont été validées par JF et traduites en kilogrammes entiers dans les fiches ; leur chargement, leurs emplacements et les faits de définition sont contrôlés.
- Les fiches des réacteurs, générateurs, radiateurs et réservoirs extrapolés sont présentes ; aucun de leurs bilans de puissance ou de chaleur n'est actuellement simulé.
- Vérifier l'agencement des radiateurs, l'ombrage, les structures et les bilans énergétiques pour chaque configuration, ainsi que l'occupation des pièces et le support de vie.
- Définir les équipements propres aux rôles : cabines de passagers, transport de vrac ou de fluides, extraction, remorquage, laboratoire et matériels de police ou militaires. Leurs capacités et leur intégration ne sont pas couvertes par le seul socle retenu.
- Affecter effectivement chaque classe et ses systèmes aux vaisseaux du monde de départ par les faits appropriés. Aucun vaisseau n'est créé ou modifié par ces fiches et préréglages.

## 6. Sources

Aucune : les valeurs sont des choix fictifs de conception, à la demande de JF.
