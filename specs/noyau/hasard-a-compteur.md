# Composant du noyau : hasard à compteur

- Statut : validé par JF le 2026-11-21, avec réserves (voir la section Réserves à la validation) ; mis en conformité avec le code construit le 2026-11-24 (colonne « État » du §5 et rapports ouverts du §9) : aucune exigence ni aucune valeur du monde modifiée
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Fournir un tirage pseudo-aléatoire qui est une fonction pure de sa clé : (racine de hasard, entité, contexte, tick local, type de tirage), le contexte étant un couple (genre, identifiant) où le genre est région ou bulle. Aucun état global, aucune dépendance à l'ordre d'appel, aucune lecture de l'horloge. Deux appels de même clé rendent la même valeur ; deux clés distinctes rendent des valeurs indépendantes au sens statistique.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A1 hasard à compteur | architecture §12 | `docs/decisions/2026-11-20-regions-et-bulles.md` §2 (clé de tirage), `docs/decisions/2026-11-20-arbitrages-cas-usage.md` §3 |
| A5 (consommateur : tirages binomiaux, de Poisson, événements à la demande) | architecture §12 | — (phase 2) |
| A6 (le rejeu doit retrouver les mêmes tirages) | architecture §5 | `docs/decisions/2026-11-20-format-des-faits.md` |

Algorithme : Philox 4×64-10 (clé 128 bits, compteur 256 bits), de la famille décrite par [@salmon2011parallel], en entiers seulement, avec des vecteurs de référence versionnés ; décision de JF du 2026-11-21, consignée dans `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` (acceptée). Ses garanties statistiques (période, résultats de batterie) sont à vérifier dans l'article.

Correspondance clé → (clé Philox, compteur) : largeurs de champ de `docs/precedents-noyau.md` (a), tableau « 4×64 », **acceptées** avec la décision 2026-11-21-hasard-ordre-et-identifiants.md : racine de hasard 64 bits (clé Philox : 64 bits restants à zéro), entité 64, contexte 8 (genre) + 56 (identifiant), tick local 64, type de tirage 32, indice du tirage 32, soit 256 bits de compteur. Valeur hors de la largeur de son champ : refusée, jamais tronquée.

Règle de clé : tant qu'une entité est possédée par une bulle, le champ « contexte » est le couple (bulle, identifiant de la bulle) ; à la sortie, le couple (région, identifiant de sa région) (`2026-11-20-regions-et-bulles.md` §2).

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | racine de hasard | entier d'un monde ou d'une exécution |
| entrée | entité | identifiant d'entité |
| entrée | contexte | couple (genre, identifiant), genre = région ou bulle (bulle si l'entité est possédée par une bulle) |
| entrée | tick local | entier du contexte |
| entrée | type de tirage | identifiant tiré d'un registre de types (par exemple « reconnaissance », C1-V3) |
| sortie | valeur brute | entier non signé de largeur fixe : mots 64 bits successifs du bloc Philox |
| sortie | clé d'ordre de traitement | entier de 64 bits par entité active, tiré avec le type de tirage « ordre-tick » et le contexte (région, identifiant) ; le tri de ces clés, départage par identifiant d'entité croissant, donne l'ordre de traitement |
| sortie | tirages dérivés | entier borné, booléen à probabilité en ppm, tirage binomial ou de Poisson : fonctions de la valeur brute, sans flottant |

Le registre de types de tirage est une donnée du moteur. Il n'est pas écrit dans les règles.

## Ordre de traitement

Décision de JF du 2026-11-21 (D2 de `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` (acceptée)). Dans un tick, seules les entités actives du tick sont triées par la clé « ordre-tick » (64 bits, contexte région, une clé par entité) ; les égalités sont départagées par identifiant d'entité croissant. Coût O(k log k) pour k entités actives ; aucune permutation de toutes les entités. L'ajout ou le retrait d'une entité absente du tick ne change pas l'ordre relatif des autres. L'ordre d'inscription des faits suit cet ordre de traitement (voir `journal-et-instantanes.md`, Q1) ; le fait `region.checkpointed` en est exclu et vient en dernier.

## 4. Invariants

- **HC-I1** Fonction pure : la valeur ne dépend que de la clé complète et de l'indice du tirage dans cette clé (argument explicite : valeur = f(clé, indice), l'indice valant 0 pour le premier tirage). L'indice n'est pas un champ de la clé ; il occupe un champ de 32 bits du compteur (largeur acceptée). Un indice hors de sa largeur est refusé, jamais tronqué.
- **HC-I2** Aucun état partagé entre appels ; l'ordre et le nombre d'appels des autres clés n'influent pas.
- **HC-I3** Chaque champ de la clé influe sur la valeur ; deux clés qui diffèrent d'un seul champ (le genre du contexte compte comme un champ) donnent des valeurs distinctes.
- **HC-I4** Une probabilité s'exprime en entier (ppm) ; aucun tirage ne passe par un flottant.
- **HC-I6** Le tirage utilise exclusivement des entiers (mots du bloc Philox) ; la clé d'ordre d'une entité est une fonction pure de (racine de hasard, entité, région, tick, « ordre-tick »), et ne dépend pas des autres entités.
- **HC-I7** Toute valeur de champ hors de sa largeur est refusée, jamais tronquée ; la correspondance clé → compteur est injective par construction (largeurs fixes dont la somme égale la taille du compteur).
- **HC-I5** Un seul appel du noyau choisit une région ou une bulle : la règle de clé de la section 2 est appliquée en un point unique.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature | État (code tel que construit) |
| --- | --- | --- | --- | --- |
| HC-T01 | HC-I1 | Pour N racines de hasard et 10 000 clés tirées, deux appels successifs de la même clé rendent la même valeur. | propriété | réalisé (`rng.rs`) |
| HC-T02 | HC-I2 | Pour N racines de hasard, évaluer les mêmes 10 000 clés dans un ordre croissant, décroissant ou mélangé donne la même table de valeurs. | métamorphique | réalisé (`rng.rs`) |
| HC-T03 | HC-I2, A7 | Évaluer les mêmes clés sur plusieurs fils d'exécution ou en un seul fil donne la même table de valeurs. | métamorphique | réalisé (`rng/statistics.rs`) |
| HC-T04 | HC-I3 | Pour chacun des cinq champs de la clé, faire varier ce seul champ sur N racines de hasard change la valeur dans la quasi-totalité des cas (aucune collision observée sur 10⁶ clés voisines ; seuil à fixer, Q3). Les cinq champs sont : racine de hasard, entité, contexte, tick local, type de tirage ; le contexte est un champ unique, couple (genre, identifiant), et le genre y compte comme composante au sens de HC-I3 ; la variation du seul genre est couverte par HC-T14. | propriété | partiel (`rng.rs`) : une clé de base, pas N racines de hasard ; voir §9 |
| HC-T05 | uniformité | Sur 10⁶ clés consécutives en tick local, la distribution des valeurs bornées respecte un test d'uniformité à un seuil fixé d'avance, pour N racines de hasard. | propriété statistique | réalisé (`rng/statistics.rs`, seuils du §9) |
| HC-T06 | indépendance | Les suites de deux entités voisines ne montrent aucune corrélation au seuil d'un test statistique fixé d'avance, pour N racines de hasard (Q3). | propriété statistique | réalisé (`rng/statistics.rs`, seuils du §9) |
| HC-T07 | règle de clé bulle | Une entité qui passe d'une région à une bulle puis revient obtient, à tick local égal, des valeurs différentes dans la bulle et dans la région, et retrouve celles de la région à la sortie. | propriété | partiel (`rng.rs`) : la règle de clé seulement, aucune bulle n'existe encore ; voir §9 |
| HC-T08 | G1 « même racine de hasard = même journal » | Deux exécutions de même racine de hasard d'un monde jouet qui consomme des tirages produisent des journaux identiques sur N racines de hasard. | porte | réalisé (`crates/toy-world/tests/toy_world.rs`) |
| HC-T09 | métamorphique | Ajouter dans un monde jouet une entité qui tire du hasard ne modifie aucun tirage des autres entités. | métamorphique | réalisé (`crates/toy-world/tests/toy_world.rs`) |
| HC-T10 | HC-I4, A5 | Un tirage à probabilité p ppm sur 10⁶ clés donne une fréquence conforme à p dans l'intervalle de confiance fixé d'avance ; p = 0 ne réussit jamais, p = 1 000 000 réussit toujours. | propriété | réalisé (`rng/statistics.rs`, seuils du §9) |
| HC-T11 | régression | Des vecteurs de référence (clé, valeur) versionnés ne changent pas entre versions du composant ; un changement exige une nouvelle version déclarée de l'algorithme. | propriété | réalisé (`rng.rs`, vecteurs de référence de Random123) |
| HC-T13 | ordre de traitement, HC-I6 | Pour N racines de hasard, l'ordre « ordre-tick » des entités actives d'une région est un ordre total (chaque entité active une fois, égalités départagées par identifiant d'entité croissant), identique à chaque appel, et ne change pas quand on évalue d'autres régions. | propriété | réalisé (`rng.rs`) |
| HC-T16 | D2, HC-I6 | Métamorphique : pour N racines de hasard, ajouter au tick des entités actives supplémentaires, ou en retirer, ne modifie pas l'ordre relatif des entités restantes ; une entité absente du tick ne modifie pas l'ordre. | métamorphique | réalisé (`rng.rs`) |
| HC-T17 | HC-I7 | Pour chacun des champs de la clé et l'indice, une valeur égale à 2^largeur (ou supérieure) est refusée et ne produit aucune valeur ; la valeur maximale 2^largeur − 1 est acceptée ; aucune troncature. | négatif | réalisé (`rng.rs`) |
| HC-T18 | D2 | Deux entités dont les clés « ordre-tick » sont égales (cas forcé par un jeu de clés de test) sont ordonnées par identifiant d'entité croissant. | propriété | partiel (`rng.rs`) : le départage est vérifié sur le tri de couples, une vraie collision de clés de 64 bits ne peut pas être fabriquée ; voir §9 |
| HC-T14 | HC-I3 | Une région et une bulle de même identifiant numérique donnent des valeurs différentes à tick local égal. | propriété | réalisé (`rng.rs`) |
| HC-T15 | tests statistiques | La batterie TestU01 [@lecuyer2007testu01], avec une liste de racines de hasard fixée et versionnée, est réussie sur le flux de tirages ; une racine de hasard par exécution. | propriété statistique | **non réalisé** : outil externe à choisir ; rapport ouvert, voir §9 |
| HC-T12 | négatif | Un type de tirage absent du registre est refusé et ne produit aucune valeur. | négatif | réalisé (`rng.rs`) |

## 6. Cas limites

- Tick local 0 ; tick local maximal ; racine de hasard 0 ; entité ou région d'identifiant minimal ou maximal.
- Plusieurs tirages du même type dans le même tick pour la même entité : la clé est identique ; la valeur du i-ième tirage est f(clé, i), l'indice étant un argument explicite et non un champ de clé (Q2, fermée par décision de JF du 2026-11-21).
- Ordre de traitement d'une région à une seule entité active, ou sans entité active ; égalité de deux clés « ordre-tick ».
- Valeur de champ égale à la borne (2^largeur − 1) acceptée, à 2^largeur refusée.
- Entité qui change de bulle dans la même région pendant un tick (C9, E8 : changement de propriété).
- Bulle fermée dont l'identifiant pourrait être réutilisé (voir TL-I2 dans `identifiant-de-bulle.md`).

## 7. Questions ouvertes

- **Q1** Algorithme et largeur : fermée par décision de JF du 2026-11-21. Philox 4×64-10 (clé 128 bits, compteur 256 bits ; remplace 4×32-10), entiers seulement, vecteurs de référence versionnés. Les garanties statistiques sont à vérifier dans l'article (non vérifiées). Débloque HC-T11.
- **Q2** Plusieurs tirages du même type par entité et par tick : fermée par décision de JF du 2026-11-21. Pas de sixième champ de clé : l'indice du tirage dans une même clé est un argument explicite de la fonction (valeur = f(clé, indice)) ; l'indice occupe un champ de 32 bits du compteur (largeur acceptée avec `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md`). Ordre de traitement des entités : fermée par décision de JF du 2026-11-21 (tri des seules entités actives par clé tirée « ordre-tick », voir section « Ordre de traitement »).
- **Q3** Seuils des tests statistiques et valeur de N : fermée par décision de JF du 2026-11-21 pour la méthode : batterie existante (TestU01, [@lecuyer2007testu01]), liste de racines de hasard fixée et versionnée, une racine de hasard par exécution. Les seuils numériques des tests de fréquence (HC-T10) et la valeur de N ont été fixés par Claude le 2026-11-23 comme paramètres de test, à confirmer par JF (§9).
- **Q4** Représentation de la racine de hasard : fermée par décision de JF du 2026-11-21 : la racine de hasard est consignée dans l'en-tête de chaque journal de région (`journal-et-instantanes.md`, Q3). Une racine de hasard par exécution : validée avec Q3.
- **Q5** Espace d'identifiants région/bulle : fermée par décision de JF du 2026-11-21. Le champ « contexte » est le couple (genre, identifiant), genre = région ou bulle.
- **Q6** Tirages dérivés pour cohortes (binomial, Poisson, A5) : fermée par décision de JF du 2026-11-21. L'interface est réservée ici ; l'algorithme est spécifié en phase 2.
- **Q7** Clé de tirage et entrée de Philox, ordre de traitement : fermée par décision de JF du 2026-11-21 (D1 et D2 de `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` (acceptée)). Philox 4×64-10 ; tri des entités actives par clé « ordre-tick », départage par identifiant d'entité ; plus de permutation complète. Largeurs de champ (section 2) : acceptées avec cette décision. Débloque HC-T04, HC-T11, HC-T13, HC-T15, JI-T16.

## 8. Sources

- Tirage à compteur : [@salmon2011parallel] (statut `a-verifier` ; pages à préciser).
- Tirages binomial et de Poisson, événements à la demande (réservés à la phase 2) : [@gillespie1977exact], [@gillespie2001approximate] (pages à préciser).
- Tests statistiques d'uniformité et d'indépendance : [@lecuyer2007testu01] (statut `a-verifier` ; pages à préciser).
- Garanties statistiques de Philox 4×64-10 : à vérifier dans l'article [@salmon2011parallel].
- Tailles de clé (128 bits) et de compteur (256 bits) de Philox 4×64-10 : à vérifier dans [@salmon2011parallel] (relevées dans `docs/precedents-noyau.md` (a), texte consulté).
- Tri par valeurs tirées pour départager des événements simultanés : [@mcglohon2021simultaneous] (flux à état dans la source ; adapté ici au hasard à compteur, voir `docs/precedents-noyau.md` (b)).

## 9. Réserves à la validation

- **Seuils de fréquence de HC-T10 et valeur de N** : paramètres de test, fixés par Claude le 2026-11-23, sans effet sur les règles du jeu : 4 racines de hasard fixes (1, 2, 3, 5), 10⁶ clés, écart de 5 déviations standard (HC-T10, HC-T06), khi-deux à 6 déviations (HC-T05). À confirmer par JF ; modifiables sans toucher au code du hasard. Code : `crates/kernel/src/rng/statistics.rs`.
- **Garanties statistiques de Philox 4×64-10** et tailles de clé et de compteur : à vérifier dans l'article [@salmon2011parallel]. Ne bloquent aucun test ; la source reste au statut `a-verifier`.
- **Rapports ouverts** (exigences sans test réalisé ou réalisées en partie ; aucune n'est une règle du jeu) :
  - **HC-T15 (TestU01), non réalisé.** La batterie TestU01 est un outil externe (bibliothèque C) : l'outil, la manière de l'appeler depuis le dépôt et la liste de racines de hasard versionnée restent à choisir (feuille de route, étape 6). Tant que HC-T15 n'est pas réalisé, l'uniformité et l'indépendance ne sont couvertes que par HC-T05, HC-T06 et HC-T10 (§5), à seuils fixés d'avance.
  - **HC-T04, partiel.** Chaque champ de la clé est varié seul à partir d'une clé de base, non sur N racines de hasard ; la variation du genre seul est couverte par HC-T14.
  - **HC-T07, partiel.** Seule la règle de clé est testée : aucune bulle n'existe encore dans le noyau, aucune entité ne passe donc réellement d'une région à une bulle. Le test complet attend la création des bulles (TL-I2, `temps-logique-et-ticks.md`).
  - **HC-T18, partiel.** Le départage par identifiant est vérifié sur le tri de couples (clé, identifiant) ; une collision réelle de clés de 64 bits ne peut pas être fabriquée.
