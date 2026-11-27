# Décision : franchissement de la porte G2

- **Date** : 2026-11-27
- **Statut** : acceptée (JF, 2026-11-27)
- **Origine** : demande de JF du 2026-11-27 (« les formalités de la porte G2 ») ; rédaction de Claude
- **Modifie** : `docs/feuille-de-route.md` (mise à jour de la section 6, appliquée)
- **Concerne** : `2026-11-26-motifs-par-cas-et-pages-facultatives.md`, `2026-11-26-sources-aide-non-bloquante.md`, `2026-11-27-reports-avant-porte-g2.md`

## 1. Critères de G2

| # | Critère | Preuve | État |
| --- | --- | --- | --- |
| 1 | La règle reproduit au moins deux motifs, extraits d'au moins un cas historique sourcé (scénarios) | Cas : Blocus continental, `heckscher1922continental` (a-verifier). Motifs DD-M1 et DD-M2 : scénarios de `crates/kernel/tests/features/droits_de_douane.feature`, passage contrôlé mot à mot (section 2), mutation vérifiée (section 3). Suite d'acceptation du noyau le 2026-11-27 : 75 scénarios réussis sur 75 | atteint avec deux motifs ; réserves en section 4 |
| 2 | Rapport de `verificateur-sources` joint à titre d'information (ne conditionne pas la porte) | Section 5 | non produit : écarté par JF (Q2) |

## 2. Contrôle des passages cités

Les passages ont été comparés au texte brut des pages déjà récupérées les 2026-11-25 et 2026-11-26. Aucune lecture nouvelle de la source (`2026-11-26-motifs-par-cas-et-pages-facultatives.md`, M3).

| Motif | Passage | Constat | Compte pour G2 |
| --- | --- | --- | --- |
| DD-M1 | Part II, chap. I : sucre brun à 50 et 75 francs par 100 kg en 1802-1803, puis 80 et 100 | trouvé mot à mot ; les valeurs des scénarios sont celles du texte | oui |
| DD-M2 | même phrase : « for French and foreign goods, respectively » | trouvé mot à mot | oui |
| DD-M3 | Part II, chap. III, « These evasions, the number of which was legion » | trouvé mot à mot, mais **il ne parle pas des douanes françaises** : il s'agit de transporteurs neutres qui contournaient les règles maritimes britanniques sur le commerce colonial (papiers de bord refaits, cargaisons échangées) | **non** : le passage ne soutient pas le motif |
| LI-M1 | Part II, chap. V, « their policy was continued without any change by the manner in which licences were granted » | trouvé mot à mot dans la page brute ; la spécification de la règle le dit « lu par résumé » | non compté ici (prudence) ; voir section 4 |

Suite donnée (Q1) : la citation du chapitre III est retirée de la spécification, du fichier de règle et de la fonctionnalité ; le contournement est une décision de conception sans source. Aucune valeur, aucun calcul et aucun scénario n'a changé.

## 3. Mutation (étape 5 du workflow Gherkin)

Aucune trace de cette étape n'a été trouvée pour ces deux fonctionnalités. Elle a été faite le 2026-11-27 : chaque mutation est appliquée à un fichier, la suite d'acceptation est lancée, le fichier est restauré. Vert constaté ensuite (75 sur 75).

| Mutation | Fichier muté | Exemple visé | Échec obtenu |
| --- | --- | --- | --- |
| le premier tarif décrété reste en vigueur | `rule/rulebook.rs` | DD-M1 | droit sous le tarif de 1806 : 4 000 au lieu de 6 400 (seul échec) |
| la table ignore l'origine | `rule/eval.rs` | DD-M2 ; LI-M1, exemple 1 | droit national : 6 000 au lieu de 4 000 |
| la part contournée n'est pas déduite | `regles/import_duty.toml` | DD-M3, exemple 1 (aussi DD-M1, M2) | masse déclarée : 10 000 au lieu de 8 000 |
| la masse déclarée est arrondie à part | `regles/import_duty.toml` | DD-M3, exemple 2 | masse déclarée : 8 000 au lieu de 8 001 (seul échec) |
| la table ignore le produit (dernière entrée) | `rule/eval.rs` | LI-M1, exemple 1 | `licence.granted` au lieu de `licence.denied` |
| la table ignore le produit (première entrée) | `rule/eval.rs` | LI-M1, exemple 2 | `licence.denied` au lieu de `licence.granted` |

Chacun des six exemples échoue sous au moins une mutation.

## 4. Réserves : ce que la porte prouve et ne prouve pas

- La porte prouve la chaîne source → règle → scénario. Elle ne prouve pas que la règle prédit quoi que ce soit : les tarifs historiques sont des données d'entrée des scénarios, DD-M1 et DD-M2 sont donc reproduits par construction (droit = masse déclarée × taux décrété).
- La part contournée (200 pour mille) est une décision de conception.
- LI-M1 : l'étape « aucune interdiction générale d'importer en vigueur » n'enregistre rien, faute de fait d'interdiction. Le scénario montre une consultation de table, pas le maintien d'une politique après son annulation.
- La source reste a-verifier, sans pages.
- Les règles du marché, sans source, ne comptent pas.

## 5. Rapport de `verificateur-sources`

Aucun rapport : JF a écarté le lancement le 2026-11-27 (Q2). Écart à la feuille de route, sans effet sur la porte (`2026-11-26-sources-aide-non-bloquante.md`).

## 6. Mise à jour de la feuille de route (appliquée le 2026-11-27)

1. En-tête : porte G2 franchie le 2026-11-27 ; phase en cours : 3.
2. Phase 2 : porte marquée franchie, avec renvoi à cette décision.
3. « Étape en cours » : phase 3.
4. Livrables et restes. Les trois premières destinations reportées répondent à Q3 ; les trois dernières lignes reprennent des conditions existantes ou sont proposées par Claude, sans question propre :

| Point | État au 2026-11-27 | Destination |
| --- | --- | --- |
| marché d'une station | fait, chargé au lancement | — |
| outil d'observation et courbes | fait | — |
| règle économique sourcée | fait (`import_duty`, `licence_decision`) | — |
| cohortes statistiques (A3, A5) | non faites | phase 3 : C3 et C5 les exigent à la porte G3 |
| lots Monte-Carlo (A7) | non faits | phase 3 : les cas de la porte G3 sont rejoués en lot |
| convertisseur de format des faits v1 → v2 | non fait, aucune version 2 | à la première version 2 d'un fait |
| HC-T15 (batterie TestU01) | non fait, aucune règle ne tire au hasard | avant la première règle qui tire au hasard |
| points ouverts de l'étape 13 (`entites.md`) | reportés au « premier code qui les exige » | même condition, sans phase |
| effet d'une licence sur le droit ; émetteur de `goods.flow.arrived` et de `licence.requested` pour un PNJ | questions ouvertes des deux règles | à la spécification du transport et des décisions de demande |

## 7. Questions fermées pour JF

- **Q1.** DD-M3 : décision de conception sans source, autre passage déjà récupéré, ou nouvelle recherche ?
- **Q2.** Fait-on lancer `verificateur-sources` ?
- **Q3.** Reports : acceptes-tu `2026-11-27-reports-avant-porte-g2.md`, et à quoi rattacher les livrables reportés ?
- **Q4.** Franchis-tu G2 avec les états et les réserves ci-dessus ?

La marque de validation des scénarios ne conditionne pas la porte ; elle reste à ajouter par JF.

## 8. Réponses de JF (2026-11-27)

- **Q1.** Sans source.
- **Q2.** Non.
- **Q3.** Phase 3 pour les cohortes et les lots ; convertisseur à la première version 2 d'un fait ; décision des reports acceptée.
- **Q4.** Oui : franchissement de G2 accepté.
