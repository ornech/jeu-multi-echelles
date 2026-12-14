# Décision : le placement du vaisseau sur son poste à quai est une affaire du client

- **Date** : 2026-12-13
- **Statut** : proposée (JF, 2026-12-13 : « oui » à la question « le décalage est-il purement visuel, donc client ? » ; rédaction par Claude)
- **S'appuie sur** : `2026-12-13-plan-de-pont-source-unique-client.md` (le client gère la vue, le serveur la réalité du monde)

## 1. Problème

À quai, le sas et la rampe cargo du vaisseau doivent tomber sur une zone libre du poste. Selon la classe et le poste, la zone de déchargement peut se superposer à un bâtiment de la station. Il faut décider qui décale le vaisseau latéralement.

## 2. Décision proposée

| Repère | Choix |
| --- | --- |
| PQ1 | Le serveur ne dit que le fait du monde : le vaisseau occupe tel poste de telle station. Il n'envoie aucune position, aucun décalage. |
| PQ2 | Le **client** place le vaisseau sur le poste. Le décalage latéral est calculé à l'écran à partir de l'ancrage du sas et de la rampe dans la scène du vaisseau et de la zone libre du poste dans la scène de la station. |
| PQ3 | Une zone de déchargement qui se superpose à un bâtiment est un défaut de scène, corrigé côté client. |
| PQ4 | Si une règle du monde doit refuser le déchargement faute de point de livraison atteignable, elle appartient au serveur et passe par le graphe de pont, jamais par des coordonnées d'écran. |

Statut : DÉCISION DE CONCEPTION, non sourcée.
