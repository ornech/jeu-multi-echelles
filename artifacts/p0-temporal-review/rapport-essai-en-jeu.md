# P0 — Rapport de l’essai en jeu

## Résultat

Les extraits du 31 décembre confirment la réactivité des requêtes et des projections. Ils montrent aussi une transition de vol de `flight=true` à `flight=false` sans changement de tick métier au même instant. Cela constitue une observation en jeu compatible avec l’exécution des échéances de vol entre les ticks métier.

## Mesures observées

| Observation | Valeur relevée | Interprétation |
|---|---:|---|
| Requêtes de vue du serveur | Environ 16 à 150 ms entre l’entrée et la réponse | Réponse rapide pour `delivery_contracts`, `balance` et `logbook` dans cet essai local. |
| Publications `aboard` / `pilot` / `systems` | Environ 2,5 s entre publications successives | La cadence réseau reste réactive pendant le vol, indépendamment du tick métier de 60 s. |
| Commande `vessel-join` | Requête client à 16:34:39.699, acceptation à 16:34:42.249 : 2,550 s | Délai de bout en bout observé côté client. Le serveur authentifie la connexion en environ 35 ms ; le reste n’est pas attribuable précisément avec ces seules traces. |
| Avancement métier | Tick 90513 à 16:34:38, tick 90514 à 16:35:23.936, tick 90515 observé ensuite | Environ 45 à 60 secondes simulées par tick, selon l’alignement de l’observation sur la frontière. |
| Transition de vol | À 16:36:07.934, le statut passe à `flight=false` alors que le tick reste 90514 | Transition observée sans attente d’un tick métier ultérieur. |

Les valeurs réseau viennent de `67bf8206-19d2-4fc1-8a92-c8f95b5a411e/Pasted text.txt`. Les publications et statuts de vol viennent de `ec9ee791-222f-4a2e-bc4a-f021b0eec817/Pasted text.txt`.

## Limites de preuve

- Les extraits ne donnent pas l’échéance physique attendue ni l’heure exacte de début de la transition. Ils montrent que la transition a été publiée entre deux ticks métier, mais ne permettent pas de mesurer son erreur temporelle par rapport à l’échéance calculée.
- Le délai de 2,550 s de `vessel-join` inclut les étapes client et serveur. Les traces ne permettent pas de séparer leur contribution complète.
- Aucun `world.advance_failed` ni `TickWentBackwards` n’apparaît dans les portions transmises.
- Cet essai ne valide pas en jeu l’alarme de freinage manuel ni l’évitement de surface. Depuis la rédaction initiale de ce rapport, leurs échéances ont été branchées à l’ordonnanceur précis ; les tests Rust ciblés correspondants passent, mais un essai en jeu avec ces événements imminents reste à faire.
- Le test Godot complet a échoué précédemment sur `test_invited_connection` : le certificat d’invitation diffère de celui écrit. Ce résultat n’est pas imputable au passage à ×1 d’après l’échec constaté, mais il empêche de déclarer la suite Godot verte.

## État P0

Le test en jeu confirme la cadence des projections, la réponse rapide aux requêtes et une transition de vol entre ticks métier. Les tests Rust des échéances automatiques, du freinage manuel et de l’évitement passent. P0 est clôturé avec réserves : la fidélité exacte de la transition à son échéance et la suite Godot complète restent des tâches de non-régression.

Les tests ciblés exécutés dans le worktree `j5-telemetry` :

- `cargo test -p kernel --test departure_order` : 39 réussis.
- `cargo test -p kernel --test hand_flight` : 5 réussis.
- `cargo test -p kernel --test ground` : 6 réussis.
- `cargo test -p server --test advance` : 11 réussis, 1 ignoré (test chronométré de 60 secondes).
- `python3 tools/check_docs.py` : 0 erreur, 0 avertissement.
