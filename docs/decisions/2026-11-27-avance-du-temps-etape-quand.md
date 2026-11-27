# Décision : l'avance du temps du monde est une étape « Quand »

- **Date** : 2026-11-27
- **Statut** : proposée
- **Modifie** : `2026-11-22-workflow-gherkin.md` (section 2, ligne « Quand »)
- **Origine** : réponse de JF du 2026-11-27 à une question fermée sur les scénarios du marché de station

## 1. Problème

La section 2 de la décision modifiée limite l'étape `Quand` à une intention, une requête ou un fait enregistré. Les comportements liés au temps (échéances de marché) se déclenchent parce que le temps du monde avance : aucun acteur n'agit, et le scénario ne peut pas émettre lui-même des faits réservés au noyau.

## 2. Décision

**T1.** Une étape `Quand` peut être une avance du temps du monde, d'une durée donnée : « Quand le temps du monde avance de 4 périodes ». Le moteur traite alors toutes les échéances de l'intervalle.

**T2.** La contrainte d'une seule étape `Quand` par exemple reste en vigueur.

**T3.** Un changement qui survient pendant l'intervalle (par exemple une production rétablie après 52 périodes) s'écrit en `Étant donné`, comme un fait daté du monde.

## 3. Ce qui ne change pas

Les autres lignes de la section 2 et les conventions d'écriture. Les définitions d'étapes ne contiennent aucune logique de jeu : elles avancent l'horloge par l'interface publique du noyau et comparent.

## 4. Conséquences

- Un exemple long ne montre que son résultat final ; les invariants à chaque tick relèvent des tests Rust.
- Premier emploi : `crates/kernel/tests/features/marche_de_station.feature`.
