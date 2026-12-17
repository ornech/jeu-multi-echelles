# Décision : rôles du client et du moteur, l'état et non les étapes

- **Date** : 2026-12-17
- **Statut** : acceptée par JF le 2026-12-17 (principe posé par JF ; « je ne veux pas casser ce qui a été fait, mais il faut clairement définir les rôles client/serveur » ; rédaction par Claude)
- **Modifie** : à l'acceptation : `2026-11-20-frontiere-client.md` (section 1, complétée, non remplacée), `docs/architecture.md` (section sur la frontière client/serveur), `specs/noyau/touche-de-projectile-signalee.md` (suppression de la vérification ultérieure de trajectoire, avec l'accord de JF sur ce `.feature` et cette spécification)
- **Concerne** : `2026-12-13-placement-a-quai-cote-client.md`, `2026-12-13-plan-de-pont-source-unique-client.md`, `2026-12-17-regime-du-client-godot.md`
- **Origine** : message de JF du 2026-12-17 : « Le client représentera toujours la réalité du joueur, le moteur la réalité du monde. Le client transmet les changements d'état d'un objet ou d'un élément et jamais les étapes qui ont conduit à ce changement d'état (dégât sur un boîtier de porte, par exemple). Ceci est particulièrement vrai pour les objets. »

## 1. Problème

`2026-11-20-frontiere-client.md` dit que le client n'envoie que des intentions et n'exécute aucune règle. Le client Godot calcule pourtant beaucoup (déplacement, combat au corps à corps, placement). Aujourd'hui, pour les boîtiers de porte, le client envoie les étapes (`hit`, `repair`, `worker-hit`, `worker-flee`…) et le noyau les rejoue. Le partage n'est écrit nulle part avec précision.

## 2. Décision proposée

| Repère | Choix |
| --- | --- |
| R1 | Le **client** représente la réalité du joueur : ce qu'il perçoit, ses gestes, ses déplacements, le déroulement d'une scène à l'écran. |
| R2 | Le **moteur** représente la réalité du monde : il garde l'état des objets et des personnes et calcule les conséquences de chaque changement d'état. |
| R3 | Pour une **action du personnage** sur le monde (ouvrir, transférer, ordonner, payer), le client envoie une intention ; le moteur la valide. Inchangé. |
| R4 | Pour l'**état d'un objet ou d'un élément** (boîtier cassé, réparé), le client envoie le changement d'état résultant, **une fois**. Il n'envoie jamais les étapes qui y ont mené (coups, passes de réparation, allers-retours du technicien). Les étapes restent dans le client. |
| R5 | Le moteur enregistre le changement d'état comme un **fait horodaté**, puis calcule tout ce qui en découle (porte bloquée, technicien demandé, coût). Il ne rejoue pas les étapes. Le client envoie l'état dans une intention ; seul le serveur émet le fait (architecture, règle « aucun acteur n'émet de faits »). |
| R6 | Les **collisions locales** (murs, projectiles, coups, caisses) sont calculées par le client, qui envoie le résultat (touche sur telle cible, objet cassé), jamais la trajectoire ni les obstacles rencontrés. Le noyau ne vérifie que la cohérence large : session, appartenance à l'équipage, pièce commune, cible existante (`touche-de-projectile-signalee.md`). |
| R7 | La **vérification de trajectoire par le serveur**, annoncée comme suite de la simplification provisoire de `touche-de-projectile-signalee.md`, est abandonnée. Un éventuel contrôle de plausibilité contre la triche sera spécifié avec le massif. |
| R8 | Seule exception, décidée le 2026-12-04 : la **collision entre un vaisseau et un astre** est tranchée par le noyau, car elle concerne des vaisseaux de PNJ sans client et touche d'autres règles (équipage, cargaison). Le refus d'un déchargement faute de point atteignable reste au serveur (`2026-12-13-placement-a-quai-cote-client.md`, PQ4). |

Statut : DÉCISION DE CONCEPTION, non sourcée.

## 3. Ce qui ne change pas

- Le client n'exécute aucune règle du jeu et ne porte aucune donnée du monde (`2026-12-17-regime-du-client-godot.md`, G4).
- Le canal transporte des faits horodatés, jamais des coefficients.
- Aucun contrôle de plausibilité n'est construit maintenant : en multijoueur massif, un client modifié pourrait déclarer un état faux. Ce contrôle viendra avec une spécification du massif, pas avant (CLAUDE.md : ne rien construire pour le massif sans spécification).

## 4. Conséquence sur le code existant

Le code actuel des boîtiers de porte (`crates/kernel/src/door_maintenance.rs`, actions `hit`, `repair`, `cancel`, `worker-*`) envoie des étapes. Il s'écarte de R4. Rien n'est réécrit tant que JF n'a pas accepté cette décision ; la mise en conformité sera ensuite un module à spécifier, avec ses scénarios, pour ne pas casser les tests et le client déjà en place. Les autres objets du monde sont à examiner au même moment.

## 5. Piège

Deux voies d'entrée dans le noyau (intention, état) doivent rester distinctes : une action qui change le monde au-delà de l'objet (payer, transférer une cargaison) reste une intention, même si le client « sait » déjà le résultat. En cas de doute sur la frontière, c'est la question « une autre règle du monde dépend-elle du résultat ? » qui tranche : oui, intention validée ; non, état à enregistrer.
