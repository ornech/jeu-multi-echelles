# Décision : manutention, le geste est local, le serveur ne reçoit qu'un fait par transfert

- **Date** : 2026-12-12
- **Statut** : acceptée (JF, 2026-12-12 : option C ; tâche conservée pour les PNJ seulement)
- **Origine** : retours de JF du 2026-12-12 (caisse qui revient aux mains, caisse téléportée, troisième conteneur déchargé sur le tarmac à l'ouverture de la porte, porte cargo bloquée) et demande d'une alternative solide aux correctifs successifs.
- **Concerne** : `specs/noyau/manutention-et-chargement.md` (B5, validée), `docs/decisions/2026-11-20-frontiere-client.md`, décision « tâches au serveur » (2026-12-05), `specs/noyau/etat-local-du-client.md` (B9).

## 1. Diagnostic

Aujourd'hui, un même geste (prendre une caisse, la poser sur un emplacement, ouvrir la rampe) existe en **deux exemplaires** : un exemplaire du client, immédiat, et un exemplaire du noyau, qui a une durée, des réservations et des refus (`handling_container_busy`, `handling_equipment_busy`, `handling_slot_busy`, `handling_task_unknown`, `ramp_moving`). Le client doit les faire concorder. Il le fait par présomptions (`_presumed`, `_placed`, `_presumed_delivery`, maintien de la rampe pendant 6 s), soit une cinquantaine de points de réconciliation dans `aboard_view.gd`.

Le journal serveur du 2026-12-12 montre le mécanisme : refus en rafale pendant qu'une tâche tourne encore, tâches annulées par le client, mouvement de rampe de 7,5 s pendant lequel toute commande est refusée. Chaque correctif masque un cas de désaccord entre les deux exemplaires ; il en reste d'autres tant que les deux existent.

Limite honnête : la cause exacte du troisième conteneur déchargé sur le tarmac n'est pas établie. L'hypothèse la plus probable est un désaccord de ce genre entre la tâche du noyau (durée, rampe exigée ouverte) et la présomption du client. Le prouver coûterait plus cher que de supprimer la classe de défaut.

## 2. Principe proposé

Le serveur tranche sur les faits du monde, pas sur ce que fait un client. Un geste n'est pas un fait du monde ; son résultat l'est.

| Élément | Propriétaire | Remarque |
|---|---|---|
| Rampe (ouverture, fermeture, durée) | client seul | Plus de fait `vessel.ramp.moved`, plus d'état serveur |
| Marche, prise, port, dépôt, guidage | client seul | Déjà le cas pour la marche |
| Position d'une caisse (quai, mains, emplacement) | client, tant que le geste dure | Aucune présomption : c'est l'état vrai pour l'affichage |
| Contenu de la soute (quelle caisse, quel emplacement) | serveur | Fait du monde, nécessaire aux contrats, à la masse, aux dommages |
| Livraison, paiement, dommages, police | serveur | Inchangé |

Un seul échange : quand la caisse est posée (ou reprise), le client envoie **une intention de transfert** « caisse X, du quai vers l'emplacement n » (ou l'inverse). Le serveur vérifie les faits du monde seulement : la caisse existe et est au bon endroit connu du monde, l'emplacement est libre, le personnage est à bord. Il enregistre `cargo.container.loaded` ou `cargo.container.unloaded`. Plus de tâche, de durée, de réservation, de verrou temporisé ni de refus « occupé ».

Un refus devient rare (fait du monde contradictoire) et traité par une règle unique : le client **se recale sur la vue serveur pour cette caisse**, sans présomption ni retenue.

## 3. Effets sur la spécification B5 validée

- Supprimés : R3 (rampe à 4 états), R4, la durée de rampe, R13 à R17 (tâche, exclusions, durée, annulation) ; R5-R6 (départ avec rampe ouverte) deviennent une règle du client (il ferme avant de déclarer le départ).
- Conservés : R7-R9 (emplacements numérotés), R18-R19 (déchargement, livraison sur la zone de dépôt), R20-R23 (départ non arrimé, dommages) ; l'arrimage est déclaré par le client dans l'intention de départ.
- Les ordres groupés au PNJ (R15, `jobs`) restent à trancher : ils demandent un temps de travail du PNJ, donc une tâche côté serveur. Voir question 2.

Ce changement modifie une spécification validée et la décision « tâches au serveur » ; il exige l'accord de JF et des mises à jour de `.feature` à lui soumettre.

## 4. Autres options

- **A. Statu quo (B5 + présomptions)** : aucun travail de spécification, mais les désaccords continuent ; JF les juge inacceptables.
- **B. Le serveur seul maître** (le client attend chaque réponse) : cohérent, mais la latence devient visible à chaque geste et contredit la consigne « le client maître du geste ».
- **C. Proposée** : client maître du geste, un fait par transfert.

Piège de C : le serveur fait confiance au client sur la position de la caisse dans le geste ; acceptable pour la tranche verticale (peu de joueurs, un monde), à rouvrir pour le massif (le serveur devra alors recouper avec la présence du personnage).

## 5. Audit serveur / client

Cette décision n'est que la première pièce de l'audit demandé par JF. Les autres domaines (marche et places, Datapad, comptoir, contrats) seront passés au même crible : « est-ce un fait du monde ou un geste ? ». Liste à produire après l'accord sur ce principe.
