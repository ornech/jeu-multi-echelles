# Composant du noyau : hasard à compteur

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Fournir un tirage pseudo-aléatoire qui est une fonction pure de sa clé : (graine, entité, contexte, tick local, type de tirage), le contexte étant un couple (genre, identifiant) où le genre est région ou bulle. Aucun état global, aucune dépendance à l'ordre d'appel, aucune lecture de l'horloge. Deux appels de même clé rendent la même valeur ; deux clés distinctes rendent des valeurs indépendantes au sens statistique.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A1 hasard à compteur | architecture §12 | `docs/decisions/2026-11-20-regions-et-bulles.md` §2 (clé de tirage), `docs/decisions/2026-11-20-arbitrages-cas-usage.md` §3 |
| A5 (consommateur : tirages binomiaux, de Poisson, événements à la demande) | architecture §12 | — (phase 2) |
| A6 (le rejeu doit retrouver les mêmes tirages) | architecture §5 | `docs/decisions/2026-11-20-format-des-faits.md` |

Algorithme : Philox 4×32-10, de la famille décrite par [@salmon2011parallel], en entiers seulement, avec des vecteurs de référence versionnés. Ses garanties statistiques (période, résultats de batterie) sont à vérifier dans l'article.

Règle de clé : tant qu'une entité est possédée par une bulle, le champ « contexte » est le couple (bulle, identifiant de la bulle) ; à la sortie, le couple (région, identifiant de sa région) (`2026-11-20-regions-et-bulles.md` §2).

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | graine | entier d'un monde ou d'une exécution |
| entrée | entité | identifiant d'entité |
| entrée | contexte | couple (genre, identifiant), genre = région ou bulle (bulle si l'entité est possédée par une bulle) |
| entrée | tick local | entier du contexte |
| entrée | type de tirage | identifiant tiré d'un registre de types (par exemple « reconnaissance », C1-V3) |
| sortie | valeur brute | entier non signé de largeur fixe : mots 32 bits successifs du bloc Philox |
| sortie | permutation d'ordre de traitement | permutation des entités d'une région pour un tick, tirée avec le type de tirage « ordre-tick » et le contexte (région, identifiant) ; algorithme de permutation à préciser en fonction des mots successifs du bloc |
| sortie | tirages dérivés | entier borné, booléen à probabilité en ppm, tirage binomial ou de Poisson : fonctions de la valeur brute, sans flottant |

Le registre de types de tirage est une donnée du moteur. Il n'est pas écrit dans les règles.

Ordre de traitement (réponse proposée, à valider par JF, Q7) : dans un tick, seules les entités actives du tick sont triées par la valeur d'une clé tirée par entité (type de tirage « ordre-tick », contexte région), le départage des égalités se faisant par identifiant d'entité croissant ; coût O(k log k) pour k entités actives, sans tirer de permutation de toutes les entités. Ce qui suit renvoie à cet ordre ; l'ordre d'inscription des faits suit cet ordre de traitement (voir `journal-et-instantanes.md`, Q1).

## 4. Invariants

- **HC-I1** Fonction pure : la valeur ne dépend que de la clé complète et de l'indice du tirage dans cette clé (argument explicite : valeur = f(clé, indice), l'indice valant 0 pour le premier tirage). L'indice n'est pas un champ de la clé (réponse proposée, à valider par JF, Q2).
- **HC-I2** Aucun état partagé entre appels ; l'ordre et le nombre d'appels des autres clés n'influent pas.
- **HC-I3** Chaque champ de la clé influe sur la valeur ; deux clés qui diffèrent d'un seul champ (le genre du contexte compte comme un champ) donnent des valeurs distinctes.
- **HC-I4** Une probabilité s'exprime en entier (ppm) ; aucun tirage ne passe par un flottant.
- **HC-I6** Le tirage utilise exclusivement des entiers (mots du bloc Philox) ; la permutation d'ordre est une fonction pure de (graine, région, tick, « ordre-tick »).
- **HC-I5** Un seul appel du noyau choisit une région ou une bulle : la règle de clé de la section 2 est appliquée en un point unique.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature |
| --- | --- | --- | --- |
| HC-T01 | HC-I1 | Pour N graines et 10 000 clés tirées, deux appels successifs de la même clé rendent la même valeur. | propriété |
| HC-T02 | HC-I2 | Pour N graines, évaluer les mêmes 10 000 clés dans un ordre croissant, décroissant ou mélangé donne la même table de valeurs. | métamorphique |
| HC-T03 | HC-I2, A7 | Évaluer les mêmes clés sur plusieurs fils d'exécution ou en un seul fil donne la même table de valeurs. | métamorphique |
| HC-T04 | HC-I3 | Pour chacun des cinq champs de la clé, faire varier ce seul champ sur N graines change la valeur dans la quasi-totalité des cas (aucune collision observée sur 10⁶ clés voisines ; seuil à fixer, Q3). Les cinq champs sont : graine, entité, contexte, tick local, type de tirage ; le contexte est un champ unique, couple (genre, identifiant), et le genre y compte comme composante au sens de HC-I3 ; la variation du seul genre est couverte par HC-T14. | propriété |
| HC-T05 | uniformité | Sur 10⁶ clés consécutives en tick local, la distribution des valeurs bornées respecte un test d'uniformité à un seuil fixé d'avance, pour N graines. | propriété statistique |
| HC-T06 | indépendance | Les suites de deux entités voisines ne montrent aucune corrélation au seuil d'un test statistique fixé d'avance, pour N graines (Q3). | propriété statistique |
| HC-T07 | règle de clé bulle | Une entité qui passe d'une région à une bulle puis revient obtient, à tick local égal, des valeurs différentes dans la bulle et dans la région, et retrouve celles de la région à la sortie. | propriété |
| HC-T08 | G1 « même graine = même journal » | Deux exécutions de même graine d'un monde jouet qui consomme des tirages produisent des journaux identiques sur N graines. | porte |
| HC-T09 | métamorphique | Ajouter dans un monde jouet une entité qui tire du hasard ne modifie aucun tirage des autres entités. | métamorphique |
| HC-T10 | HC-I4, A5 | Un tirage à probabilité p ppm sur 10⁶ clés donne une fréquence conforme à p dans l'intervalle de confiance fixé d'avance ; p = 0 ne réussit jamais, p = 1 000 000 réussit toujours. | propriété |
| HC-T11 | régression | Des vecteurs de référence (clé, valeur) versionnés ne changent pas entre versions du composant ; un changement exige une nouvelle version déclarée de l'algorithme. | propriété |
| HC-T13 | ordre de traitement | Pour N graines, la permutation « ordre-tick » d'une région est une permutation valide (chaque entité une fois), identique à chaque appel, et ne change pas quand on évalue d'autres régions. | propriété |
| HC-T14 | HC-I3 | Une région et une bulle de même identifiant numérique donnent des valeurs différentes à tick local égal. | propriété |
| HC-T15 | tests statistiques | La batterie TestU01 [@lecuyer2007testu01], avec une liste de graines fixée et versionnée, est réussie sur le flux de tirages ; une graine par exécution. | propriété statistique |
| HC-T12 | négatif | Un type de tirage absent du registre est refusé et ne produit aucune valeur. | négatif |

## 6. Cas limites

- Tick local 0 ; tick local maximal ; graine 0 ; entité ou région d'identifiant minimal ou maximal.
- Plusieurs tirages du même type dans le même tick pour la même entité : la clé est identique ; la valeur du i-ième tirage est f(clé, i), l'indice étant un argument explicite et non un champ de clé (Q2, réponse proposée, à valider par JF).
- Permutation d'ordre d'une région à une seule entité ou vide.
- Entité qui change de bulle dans la même région pendant un tick (C9, E8 : changement de propriété).
- Bulle fermée dont l'identifiant pourrait être réutilisé (voir TL-I2 dans `temps-logique-et-ticks.md`).

## 7. Questions ouvertes

- **Q1** Algorithme et largeur : fermée par décision de JF du 2026-11-21. Philox 4×32-10 (famille de [@salmon2011parallel]), entiers seulement, vecteurs de référence versionnés. Les garanties statistiques sont à vérifier dans l'article (non vérifiées). Débloque HC-T11.
- **Q2** Plusieurs tirages du même type par entité et par tick : réponse proposée, à valider par JF. Pas de sixième champ de clé : l'indice du tirage dans une même clé est un argument explicite de la fonction (valeur = f(clé, indice)) ; la façon dont l'indice se traduit en mots du bloc puis en compteur interne reste à préciser. Ordre de traitement des entités : fermée par décision de JF du 2026-11-21 (permutation tirée par tick, type « ordre-tick », contexte région ; l'algorithme de permutation en fonction des mots successifs du bloc reste à préciser).
- **Q3** Seuils des tests statistiques et valeur de N : réponse proposée, à valider par JF : batterie existante (TestU01, [@lecuyer2007testu01]) avec liste de graines fixée et versionnée ; une graine par exécution. Seuils numériques propres aux tests de fréquence (HC-T10) et valeur de N : restent ouverts.
- **Q4** Représentation de la graine : fermée par décision de JF du 2026-11-21 : la graine est consignée dans l'en-tête de chaque journal de région (`journal-et-instantanes.md`, Q3). Une graine par exécution : réponse proposée, à valider par JF (voir Q3).
- **Q5** Espace d'identifiants région/bulle : fermée par décision de JF du 2026-11-21. Le champ « contexte » est le couple (genre, identifiant), genre = région ou bulle.
- **Q7** Clé de tirage et entrée de Philox : réponse proposée, à valider par JF ; non tranché. (a) Philox 4×32-10 a une clé de 64 bits et un compteur de 128 bits (à vérifier dans [@salmon2011parallel]), alors que la clé de tirage a cinq champs, plus large. Correspondance clé complète → (clé Philox, compteur) à définir : injective ou non ? Si non, quelle probabilité de collision est acceptable ? 4×32 est-il adéquat face à 4×64 ? Bloque HC-T04, HC-T11, HC-T15. (b) Ordre de traitement : le tri des seules entités actives par clé « ordre-tick », départage par identifiant d'entité, est proposé (coût O(k log k)) ; question ouverte : coût de la permutation complète de toutes les entités contre la porte G1 (banc de 100 000 entités). Bloque HC-T13, JI-T16. Voir `docs/precedents-noyau.md` (a, b).
- **Q6** Tirages dérivés pour cohortes (binomial, Poisson, A5) : reste ouverte. Proposition : l'interface est réservée ici, l'algorithme est spécifié en phase 2.

## 8. Sources

- Tirage à compteur : [@salmon2011parallel] (statut `a-verifier` ; pages à préciser).
- Tirages binomial et de Poisson, événements à la demande (réservés à la phase 2) : [@gillespie1977exact], [@gillespie2001approximate] (pages à préciser).
- Tests statistiques d'uniformité et d'indépendance : [@lecuyer2007testu01] (statut `a-verifier` ; pages à préciser).
- Garanties statistiques de Philox 4×32-10 : à vérifier dans [@salmon2011parallel].
- Tailles de clé (64 bits) et de compteur (128 bits) de Philox 4×32-10 : à vérifier dans [@salmon2011parallel].
