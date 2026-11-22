# Décision : le robot consigne par réaction à des faits, selon un protocole en données

- **Date** : 2026-11-22
- **Statut** : acceptée
- **Modifie** : `2026-11-20-journal-de-bord.md` (section « Protocole de consignation des robots » ; point complémentaire 2, fidélité du journal du robot)
- **Concerne** : `2026-11-21-protocole-commun-robots.md` ; `2026-11-20-assistant-personnel.md` ; `2026-11-21-complement-robot-assistant.md` ; `2026-11-20-format-des-faits.md` (A12, émetteurs) ; `crates/kernel/tests/features/journal_de_bord.feature` (règles 1 et 2)
- **Origine** : décision de JF du 2026-11-22 (retour sur la Phase 4, question de conception sur la consignation réactive)

## Raison du changement

La décision du journal de bord dit que le robot de base tient un journal fidèle, mais ne dit pas comment : la première version du `.feature` faisait du robot un acteur qui soumet une intention de consigner, puis un rejet (`robot.false_entry`) quand l'entrée ne correspond à aucun fait. Cela fait de la fidélité un contrôle appliqué après coup. JF tranche : la fidélité est structurelle.

## Décision

1. **Le robot consigne par réaction à des faits enregistrés.** Une entrée du robot est la conséquence d'un fait déjà présent dans le journal de faits ; elle ne naît pas d'une intention du robot.
2. **Le protocole de consignation, défini en données, fixe pour chaque type de fait s'il est consigné** (et avec quel identifiant de message et quels paramètres, exigence A12). Il varie selon le modèle de robot et ses mises à jour, comme avant.
3. **Omettre ou retarder une consignation n'est possible que par une modification illégale du robot** (sa modification reste un choix du joueur, avec ses risques : `2026-11-21-complement-robot-assistant.md`). Sans modification, le robot consigne tout fait que son protocole désigne, sans délai propre.
4. Le joueur, lui, continue d'ajouter ses entrées, y compris fausses, avec son nom comme auteur ; le point complémentaire 2 de `journal-de-bord` est inchangé pour lui.
5. Les entrées restent immuables et seulement annotables (`2026-11-21-journal-original-copie-acces.md`).

## Conséquences

- Une fausse entrée du robot n'est plus une intention rejetée : elle est impossible par construction. Le motif `robot.false_entry` est supprimé. L'ordre du joueur au robot de consigner une entrée hors protocole relève du module d'ordres (question Q-H de `journal_de_bord.feature`), pas de cette décision.
- Le rejet du texte libre pour le robot change de nature : il n'y a plus d'intention du robot à rejeter. Le texte libre est impossible parce que le protocole ne produit que des identifiants de message.
- Un mécanisme « fait enregistré, puis entrée du robot » est à spécifier : qui émet `logbook.entry.recorded` (le moteur du monde, `x-emitters` à ajuster), avec quelle causalité (`causation_id` vers le fait consigné) et à quel tick.
- Le contenu du protocole (quels types de fait, par modèle) reste à spécifier, avec ses sources ; il n'est pas fixé ici.

## À vérifier

- Aucune source nouvelle n'est invoquée ; les bases réelles possibles du protocole (journal de bord maritime, compte rendu matériel en aéronautique) restent « à vérifier ».
