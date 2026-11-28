# Décision : une colonie agricole sur Mars, des métaux depuis B1, et le service de ravitaillement précisé

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Modifie** : `2026-11-28-choix-du-transport.md` (section 2, ligne « départ » ; section 3, seconde station) ; `2026-11-28-cadrage-du-transport.md` (section 1, « emplacement des deux stations »)
- **Concerne** : `2026-11-28-achats-en-credits.md` (section 4, points 1 et 2) ; `2026-11-27-marche-de-depart-a-l-amorcage.md` (proposée) ; `2026-11-27-minimum-vital-des-stations.md` (proposée)
- **Origine** : demande de JF du 2026-11-28 (on n'installe pas une station pour faire du textile : il se fait sur une planète, avec des fibres naturelles) et réponses à des questions fermées ; rédaction de Claude ; acceptée par JF le 2026-11-28 (question fermée)

## 1. Raison du changement

Les décisions du transport faisaient produire textile et sucre sur des stations, dont un second comptoir sur Phobos. Une station n'est pas installée pour cela.

## 2. Géographie (choix de JF)

| Point | Choix |
| --- | --- |
| textile et sucre | cultivés à la surface de Mars, sous serres ; aucune station n'en produit |
| second lieu | la colonie agricole **Les Serres d'Utopia** |
| Comptoir de Stickney | remplacé par la colonie dans cette version ; il reviendra comme troisième lieu |
| station B1 | reste sur Deimos ; elle vend des métaux à la colonie |

## 3. Valeurs

Statut : CHOIX FICTIF, provisoires. Le Comptoir de Stickney n'étant pas créé, ses valeurs de population passent à la colonie.

| Point | Valeur |
| --- | --- |
| habitants de la colonie | ouvriers : 7 200 adultes et 1 600 enfants ; cadres : 1 800 et 400 |
| catégories et organisation au pouvoir | celles de B1, et la même régie |
| caisse de la colonie | 10 000 000 crédits |
| stocks de départ | 4 semaines de consommation de référence, dans les deux lieux |
| prix de départ et de référence | 15 crédits le kilogramme, pour les trois biens |
| couverture | 4 semaines |

| Bien, par semaine | Colonie : produit | Colonie : consomme | B1 : produit | B1 : consomme |
| --- | --- | --- | --- | --- |
| textile | 68 400 kg | 11 400 kg (ses habitants) | 0 | 57 000 kg (ses habitants) |
| sucre | 68 400 kg | 11 400 kg (ses habitants) | 0 | 57 000 kg (ses habitants) |
| métaux | 0 | 114 000 kg (demande fixe) | 171 000 kg | 57 000 kg (demande fixe) |

| Sensibilités | Consommation | Prix |
| --- | --- | --- |
| textile | 500 | 100 |
| sucre | 500 | 300 |
| métaux (comme le textile) | 500 | 100 |

La demande de métaux ne dépend pas des habitants : en manquer ne prive personne et ne fait partir personne. La production de B1 est une donnée fixe, sans lien avec la mine d'astéroïde : le point à contrôler sur la matière de sa réserve reste ouvert.

**Navette** : propriété de la régie, immatriculation « NAV-0001 », pavillon « libre », même équipement que l'Aube, 24 000 kg de carburant au départ, vol à 1 g. Elle démarre vide à la colonie.

## 4. Service de ravitaillement (choix de JF)

Précise la section 2 de `2026-11-28-choix-du-transport.md`.

| Point | Choix |
| --- | --- |
| manque et surplus | mesurés sur la réserve voulue à la **consommation normale** (au prix de référence), et non sur la consommation demandée du moment |
| seuil de 10 t | sur le **total des biens** chargeables ; le cargo prend alors tout ce qui manque, dans sa soute |
| moyens de l'acheteur | seul ce que l'acheteur peut **payer** compte dans le seuil |
| productions | valeurs fixes en données ; la conduite générale d'une station est un sujet à venir |

La réserve voulue de la règle de prix ne change pas : elle suit toujours la consommation demandée.

## 5. Ce que montre la simulation de conception

Calcul hors du moteur, sur 10 ans, population fixe ou en hausse de 0,3 % par an.

| Situation | Résultat |
| --- | --- |
| sans coupure, population fixe | stocks à la réserve voulue, prix à 15, caisses stables |
| population en hausse | prix du textile et du sucre à B1 vers 16 ; 98,8 % de la consommation de référence servie |
| service coupé 1, 8 ou 26 semaines | le commerce reprend dans tous les cas simulés ; une caisse peut tomber à zéro un temps |
| manque mesuré sur la consommation demandée (écarté) | une semaine de coupure arrête le commerce pour toujours |
| moyens de l'acheteur non comptés (écarté) | après 8 semaines de coupure, le cargo reste bloqué, les prix tombent à 1 crédit |

## 6. Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| chaque lieu produit ce qu'il peut raisonnablement produire | atterrissage, atmosphère et pesanteur de Mars ignorés pour l'instant |
| échanges dans les deux sens, caisses équilibrées sans recettes inventées | productions et demande de métaux fixes : elles ne suivent ni la population ni les prix |
| le cargo ne reste jamais bloqué par un acheteur sans argent | il connaît stocks, caisses et prix sur-le-champ : à remplacer par le modèle des connaissances |

## 7. Conséquences

1. La consommation « 58 semaines puis ruine » des achats en crédits ne s'applique plus : B1 a des recettes.
2. B1 ne produisant plus de textile ni de sucre, les valeurs attendues du marché au lancement changent.
3. Le minimum vital des stations (proposée) garde sa liste : vivres, eau et énergie produits sur place ; textile et sucre importés.

Aucun code n'est écrit par cette décision.
