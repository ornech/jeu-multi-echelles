# Composant du noyau : hasard à compteur

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Fournir un tirage pseudo-aléatoire qui est une fonction pure de sa clé : (graine, entité, région ou bulle, tick local, type de tirage). Aucun état global, aucune dépendance à l'ordre d'appel, aucune lecture de l'horloge. Deux appels de même clé rendent la même valeur ; deux clés distinctes rendent des valeurs indépendantes au sens statistique.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A1 hasard à compteur | architecture §12 | `docs/decisions/2026-11-20-regions-et-bulles.md` §2 (clé de tirage), `docs/decisions/2026-11-20-arbitrages-cas-usage.md` §3 |
| A5 (consommateur : tirages binomiaux, de Poisson, événements à la demande) | architecture §12 | — (phase 2) |
| A6 (le rejeu doit retrouver les mêmes tirages) | architecture §5 | `docs/decisions/2026-11-20-format-des-faits.md` |

Règle de clé : tant qu'une entité est possédée par une bulle, le champ « région ou bulle » contient l'identifiant de la bulle ; à la sortie, celui de sa région (`2026-11-20-regions-et-bulles.md` §2).

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | graine | entier d'un monde ou d'une exécution |
| entrée | entité | identifiant d'entité |
| entrée | contexte | identifiant de région, ou de bulle si l'entité est possédée par une bulle |
| entrée | tick local | entier du contexte |
| entrée | type de tirage | identifiant tiré d'un registre de types (par exemple « reconnaissance », C1-V3) |
| sortie | valeur brute | entier non signé de largeur fixe |
| sortie | tirages dérivés | entier borné, booléen à probabilité en ppm, tirage binomial ou de Poisson : fonctions de la valeur brute, sans flottant |

Le registre de types de tirage est une donnée du moteur. Il n'est pas écrit dans les règles.

## 4. Invariants

- **HC-I1** Fonction pure : la valeur ne dépend que de la clé complète.
- **HC-I2** Aucun état partagé entre appels ; l'ordre et le nombre d'appels des autres clés n'influent pas.
- **HC-I3** Chaque champ de la clé influe sur la valeur ; deux clés qui diffèrent d'un seul champ donnent des valeurs distinctes.
- **HC-I4** Une probabilité s'exprime en entier (ppm) ; aucun tirage ne passe par un flottant.
- **HC-I5** Un seul appel du noyau choisit une région ou une bulle : la règle de clé de la section 2 est appliquée en un point unique.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature |
| --- | --- | --- | --- |
| HC-T01 | HC-I1 | Pour N graines et 10 000 clés tirées, deux appels successifs de la même clé rendent la même valeur. | propriété |
| HC-T02 | HC-I2 | Pour N graines, évaluer les mêmes 10 000 clés dans un ordre croissant, décroissant ou mélangé donne la même table de valeurs. | métamorphique |
| HC-T03 | HC-I2, A7 | Évaluer les mêmes clés sur plusieurs fils d'exécution ou en un seul fil donne la même table de valeurs. | métamorphique |
| HC-T04 | HC-I3 | Pour chacun des cinq champs de la clé, faire varier ce seul champ sur N graines change la valeur dans la quasi-totalité des cas (aucune collision observée sur 10⁶ clés voisines ; seuil à fixer, Q3). | propriété |
| HC-T05 | uniformité | Sur 10⁶ clés consécutives en tick local, la distribution des valeurs bornées respecte un test d'uniformité à un seuil fixé d'avance, pour N graines. | propriété statistique |
| HC-T06 | indépendance | Les suites de deux entités voisines ne montrent aucune corrélation au seuil d'un test statistique fixé d'avance, pour N graines (Q3). | propriété statistique |
| HC-T07 | règle de clé bulle | Une entité qui passe d'une région à une bulle puis revient obtient, à tick local égal, des valeurs différentes dans la bulle et dans la région, et retrouve celles de la région à la sortie. | propriété |
| HC-T08 | G1 « même graine = même journal » | Deux exécutions de même graine d'un monde jouet qui consomme des tirages produisent des journaux identiques sur N graines. | porte |
| HC-T09 | métamorphique | Ajouter dans un monde jouet une entité qui tire du hasard ne modifie aucun tirage des autres entités. | métamorphique |
| HC-T10 | HC-I4, A5 | Un tirage à probabilité p ppm sur 10⁶ clés donne une fréquence conforme à p dans l'intervalle de confiance fixé d'avance ; p = 0 ne réussit jamais, p = 1 000 000 réussit toujours. | propriété |
| HC-T11 | régression | Des vecteurs de référence (clé, valeur) versionnés ne changent pas entre versions du composant ; un changement exige une nouvelle version déclarée de l'algorithme. | propriété |
| HC-T12 | négatif | Un type de tirage absent du registre est refusé et ne produit aucune valeur. | négatif |

## 6. Cas limites

- Tick local 0 ; tick local maximal ; graine 0 ; entité ou région d'identifiant minimal ou maximal.
- Plusieurs tirages du même type dans le même tick pour la même entité : la clé est alors identique. Le besoin d'un indice supplémentaire est la question Q2.
- Entité qui change de bulle dans la même région pendant un tick (C9, E8 : changement de propriété).
- Bulle fermée dont l'identifiant pourrait être réutilisé (voir TL-I2 dans `temps-logique-et-ticks.md`).

## 7. Questions ouvertes

- **Q1** Algorithme et largeur de la fonction de tirage : non choisis. La littérature sur les générateurs à compteur [@salmon2011parallel] en fournit une famille ; le choix et ses garanties statistiques sont à valider par JF. Bloque HC-T11.
- **Q2** Plusieurs tirages du même type par entité et par tick : un indice d'ordre fait-il partie de la clé ? La clé décrite en architecture a cinq champs. Un sixième champ serait une modification de A1 : décision à prendre par JF. Bloque le cas limite correspondant.
- **Q3** Seuils des tests statistiques (uniformité, indépendance, collisions) et valeur de N : à fixer d'avance par JF ; sinon les tests ne sont pas décidables.
- **Q4** Représentation de la graine : une graine par monde ou une graine par exécution de lot (Monte-Carlo, A7) ? Le journal doit la consigner pour le rejeu : par quel fait ? Voir `journal-et-instantanes.md`, Q3.
- **Q5** Les identifiants (entité, région, bulle) partagent-ils un espace numérique commun, ou le champ « région ou bulle » doit-il porter une marque du genre pour éviter qu'une région et une bulle aient la même valeur ? Bloque HC-I3 pour ce champ.
- **Q6** Les tirages dérivés pour cohortes (binomial, Poisson, A5) relèvent-ils de ce composant ou de la phase 2 ? Proposition : l'interface est réservée ici, l'algorithme est spécifié en phase 2.

## 8. Sources

- Tirage à compteur : [@salmon2011parallel] (statut `a-verifier` ; pages à préciser).
- Tirages binomial et de Poisson, événements à la demande (réservés à la phase 2) : [@gillespie1977exact], [@gillespie2001approximate] (pages à préciser).
- Tests statistiques d'uniformité et d'indépendance : source à trouver.
