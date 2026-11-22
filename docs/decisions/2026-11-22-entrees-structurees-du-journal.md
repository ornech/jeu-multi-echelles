# Décision : une entrée écrite par un personnage est une affirmation structurée

- **Date** : 2026-11-22
- **Statut** : acceptée
- **Modifie** : `2026-11-20-journal-de-bord.md` (section « Décision », ligne « par le joueur : notes libres, hypothèses, ambitions » ; point complémentaire 2, « fausses entrées »)
- **Concerne** : `2026-11-22-auteurs-du-journal.md` ; `2026-11-22-consignation-reactive-du-robot.md` ; `2026-11-20-format-des-faits.md` (A8, A12) ; `schemas/facts/assertion.learned.v1.schema.json`
- **Origine** : décision de JF du 2026-11-22

## Raison du changement

Un texte libre ne peut ni se comparer à la vérité ni s'afficher dans la langue du joueur (A12). Les questions Q10, Q11 et Q12 des cas d'usage C4, C1 et C3 (« comment une note libre est-elle représentée ? ») restaient sans réponse.

## Décision

1. **Une entrée écrite par un personnage est une affirmation structurée** : un type de fait affirmé et ses paramètres, dans le même vocabulaire que les faits du monde (`domaine.objet.verbe_au_passé`). La structure suit la charge utile `claim` du schéma `assertion.learned` (type de fait, paramètres).
2. **Le moteur peut comparer l'affirmation à la vérité** (le journal de faits). Une entrée fausse est un **mensonge détectable lors d'un contrôle** ; l'écrire reste possible (point complémentaire 2 de `journal-de-bord`), avec le risque d'être découvert.
3. **Les « notes libres » du journal sont supprimées.** Hypothèses et ambitions n'entrent plus dans le journal ; un bloc-notes client, hors du monde, pourra les accueillir plus tard (point 4).
4. **Un bloc-notes du client, hors du monde, reste possible plus tard.** Il n'est pas un document du monde, ne se transmet pas et n'a aucun effet de jeu.
5. **Un personnage ne peut affirmer que les types de faits propres à un journal de bord**, c'est-à-dire ceux des catégories d'entrée (navigation, avarie, cargaison, quart…). La liste de ces types est en données.
6. L'entrée du robot reste un identifiant de message avec paramètres (consignation réactive) ; cette décision ne la modifie pas.

## Conséquences

- Le schéma `logbook.entry.recorded` doit porter l'affirmation d'un personnage (voir le tableau des impacts de `specs/noyau/mcd-tranche-verticale.md`, section 4). Rien n'est modifié ici.
- Le contrôle qui compare une entrée à la vérité est une règle de jeu à sourcer, hors de cette décision (question « nature du journal secret (C5) », déclencheur : règle de falsification).
- Les questions Q10 (C4), Q11 (C1) et Q12 (C3) trouvent leur réponse ici ; elles y renvoient.
