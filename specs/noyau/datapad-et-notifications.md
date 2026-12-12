# Composant du noyau : notifications de livraison et Datapad (B8)

- Statut : validée par JF le 2026-12-12
- Date : 2026-12-11
- Code : client : Datapad et ligne de notification de la vue du bord ; noyau : aucune règle nouvelle (lecture des faits de B7)
- Porte visée : jalon Commerce, bloc B8 (`docs/decisions/2026-12-10-jalon-commerce.md`, ordre A9)
- Suppose : `specs/noyau/reception-et-paiement.md` (B7), `specs/noyau/comptoir-et-terminal-commercial.md` (R5), `specs/noyau/manutention-et-chargement.md` (B5)
- Source des règles : référentiel du jalon Commerce (session du 2026-12-10), bloc B8

## 1. Objet

Le joueur doit savoir ce qui arrive à ses contrats sans retourner au comptoir. Deux interfaces, qui ne font que lire les faits de B7 et émettre une intention existante :

1. une **notification** brève quand un fait le concerne ;
2. le **Datapad**, appareil personnel du personnage, qui liste ses contrats et leur état.

Exemple : le commandant décharge une caisse chez le destinataire. La notification « Contrat 12 : reçu 40 sur 50, en attente » apparaît ; au Datapad, il choisit « Clore la livraison partielle » : le contrat est clos et payé au prorata.

## 2. Périmètre

Dans le périmètre : contenu et déclenchement des notifications ; liste des contrats au Datapad ; la seule commande du Datapad, `delivery.contract.close_partial`.

Hors périmètre : acceptation d'un contrat (refusée hors comptoir, motif `delivery_not_at_counter`, comptoir R5) ; réputation (B7, section 6) ; commandes de manutention et de rampe (B5) ; sons et habillage, qui sont des assets du client.

## 3. Règles

- R1. Une notification est produite par le client à la lecture d'un fait ; le noyau n'écrit aucun texte (A12) et n'émet aucun fait de notification.
- R2. Faits notifiés, et seulement ceux qui concernent un contrat du personnage : `delivery.documents.presented` avec quantité reçue inférieure à la prévue (« reçu n sur m ») ; `delivery.contract.completed` (clôture) ; `delivery.contract.part.settled` et `credit.bill.issued` (paiement : le montant) ; `delivery.contract.part.late` (retard) ; `cargo.container.damaged` sur un conteneur sous contrat (perte).
- R3. Une notification ne révèle que ce que croit le personnage (A15) : elle suit l'arrivée du fait au personnage, pas l'événement physique. Un fait déjà notifié ne l'est pas deux fois, y compris après reconnexion ou rejeu (clé : identifiant du fait).
- R4. Le Datapad liste, pour le personnage, ses contrats acceptés ou clos : bien, provenance, destination, quantité prévue et reçue, échéance, état (actif, partiel, clos, expiré), paiement perçu. Les données viennent de la vue du personnage ; aucune n'est recalculée par le client.
- R5. Hors comptoir, le Datapad ne montre aucune offre et n'accepte aucun contrat (comptoir R5).
- R6. Commande unique : « Clore la livraison partielle » émet `delivery.contract.close_partial` (contrat). Elle n'est offerte que pour un contrat actif dont la quantité reçue est non nulle ; le serveur reste juge (R6 de B7 : refus d'une quantité nulle, d'un contrat déjà clos).
- R7. Affichage d'abord, réconciliation ensuite : à l'appui, le Datapad montre le contrat « en clôture » ; la confirmation du fait le passe à « clos », un refus le rétablit avec le motif.
- R9. Une notification s'efface seule après quelques secondes (valeur du client, corrigeable) et rejoint l'historique du Datapad, borné aux dernières entrées ; l'historique est une aide d'affichage, jamais un état du monde.
- R8. Le Datapad s'ouvre par une touche, à tout moment. Il est un objet que le personnage porte ; il n'a aucune position dans le monde ; sa portée de réseau est réglée par `specs/noyau/datapad.md` (3.2). La ligne d'état de la vue du bord (annonce des conteneurs mis à disposition) cède la place aux notifications (aboard_view, R18).

## 4. Intentions

| Intention | Qui | Refus principaux |
|---|---|---|
| `delivery.contract.close_partial` (contrat) | le personnage, depuis le Datapad | quantité reçue nulle, contrat inconnu ou déjà clos (B7 R6, R7) |

Aucune autre intention. Aucun nouveau fait.

## 5. Invariants

- **DP-I1.** Le Datapad et les notifications n'écrivent rien dans le monde, sauf par `close_partial`.
- **DP-I2.** Un fait donne au plus une notification.
- **DP-I3.** Les montants affichés sont ceux des faits, en entiers ; aucun calcul de paiement côté client.

## 6. Tests

| Id | Exigence | Test | Genre |
|---|---|---|---|
| DP-T01 | R2 | Chaque fait de R2 produit la notification attendue ; un fait d'un autre personnage n'en produit aucune. | client |
| DP-T02 | R3 | Rejeu des mêmes faits après reconnexion : aucune notification en double. | client, négatif |
| DP-T03 | R4, R5 | Liste exacte des contrats du personnage ; aucune offre hors comptoir. | client |
| DP-T04 | R6, R7 | La clôture partielle montre « en clôture » puis « clos » ; un refus du serveur rétablit l'état avec le motif. | client |
| DP-T05 | R6 | Bouton absent pour quantité reçue nulle ou contrat clos. | client, négatif |
| DP-T06 | DP-I3 | Montant affiché égal au montant du fait pour une clôture partielle (prorata arrondi à l'entier inférieur). | acceptation |

## 7. Questions ouvertes

Aucune. Tranchées par JF le 2026-12-11 : la notification s'efface seule d'une ligne brève et reste relisible dans un historique borné du Datapad (R9) ; le Datapad s'ouvre par une touche à tout moment (R8).
