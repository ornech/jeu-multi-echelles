# Composant du noyau : réception automatique et paiement (B7)

- Statut : validée par JF le 2026-12-11
- Date : 2026-12-11
- Code : `crates/kernel/src/kernel.rs` (réception après déchargement, clôture partielle), `crates/kernel/src/delivery.rs` (paiement proportionnel)
- Porte visée : jalon Commerce, bloc B7 (`docs/decisions/2026-12-10-jalon-commerce.md`, ordre A9)
- Suppose : `specs/noyau/manutention-et-chargement.md` (B5, déchargement), `specs/noyau/contrats-de-livraison-et-stations-provisoires.md` (contrat, manifeste, pénalité de retard, dépôt), `specs/noyau/socle-monetaire-des-contrats.md` (paiement conservatif)
- Source des règles : référentiel du jalon Commerce (session du 2026-12-10), bloc B7

## 1. Objet

Aujourd'hui, la livraison se conclut par une intention explicite, prise au comptoir (`delivery.contract.complete`). Le référentiel veut le contraire : **déposer le conteneur dans la zone de réception de sa destination suffit**. Cette spécification fait de la réception une conséquence du déchargement, et règle la clôture partielle et le paiement.

## 2. Périmètre

Dans le périmètre : réception automatique après un déchargement ; clôture d'un contrat livré en totalité ; livraison partielle définitive ; paiement unique et proportionnel ; entrée dans le stock du destinataire ; aucun doublon.

Hors périmètre : notification et Datapad (B8, qui lisent les faits de cette spécification) ; réputation (le référentiel la veut perçue par le comportement des PNJ, à calibrer avec JF : aucun fait de réputation n'est créé ici, voir section 6) ; récupération physique par les PNJ (client) ; pénalité de retard et dépôt de garantie (déjà réglés par le contrat de livraison, réutilisés tels quels).

## 3. Règles

- R1. **La simple arrivée n'est pas une livraison.** Aucun contrat n'est clôturé par l'arrivée d'un vaisseau ni par l'amarrage.
- R2. **Réception.** Quand un conteneur est déchargé (fait `cargo.container.unloaded`) à la station destinataire d'un contrat accepté dont c'est le conteneur, le noyau vérifie : identifiant du conteneur, destination, bien, contrat encore accepté, état d'inspection (aucune inspection en attente ou non conforme). Si tout concorde, la réception a lieu au même tick ; sinon rien ne se passe et le contrat reste actif. Un conteneur déposé ailleurs que chez le destinataire ne valide rien. Le geste du joueur (intention `handling.transfer`, sortie du conteneur de la soute) à la station destinataire vaut déchargement (décision de JF, 2026-12-12) : le noyau enregistre `cargo.container.unloaded` pour tout le contenu, puis la réception et le paiement ont lieu dans le même tick. Hors de la destination, la sortie ne fait que déplacer le conteneur. Scénarios : `boucle-du-contrat.feature`.
- R3. **Manifeste.** La réception enregistre elle-même le manifeste (contrat, destination, conteneur, bien, quantité effectivement déchargée) par le fait existant `delivery.documents.presented`, sans intention de présentation. Un manifeste déjà enregistré n'est pas remplacé (règle existante).
- R4. **Quantité reçue.** La quantité reçue est celle du conteneur au moment du déchargement : elle diminue des pertes de manutention (`cargo.container.damaged`, B5). Elle est toujours entière.
- R5. **Clôture totale.** Si la quantité reçue atteint la quantité prévue (à la tolérance du bien près, règle existante), le contrat est clôturé : `delivery.contract.completed`, règlement du dépôt moins la pénalité de retard (`delivery.contract.part.settled`, règle existante), facture payée au compte personnel (`credit.bill.issued`, règle existante), pour le montant plein.
- R6. **Livraison partielle.** Si la quantité reçue est inférieure, le contrat reste actif et rien n'est payé. Le contenu déchargé entre quand même dans le stock du destinataire (aucune disparition). Le joueur peut alors déclarer la livraison partielle définitive (intention `delivery.contract.close_partial`, émise depuis le Datapad en B8) : le contrat est clôturé avec la quantité reçue, le dépôt est réglé comme en R5, et le **paiement est proportionnel** : `paiement × reçu / prévu`, arrondi à l'entier inférieur (jamais de flottant). Une quantité reçue nulle est refusée.
- R7. **Paiement unique.** Un contrat clôturé ne peut plus l'être : toute nouvelle réception, intention ou rejeu est sans effet (le statut du contrat est le verrou, il fait partie de l'état rejoué).
- R8. **Retard.** Une livraison hors délai reste possible ; la pénalité est celle du contrat de livraison, appliquée une seule fois, imputée sur le dépôt (règle existante).
- R9. **Intention existante.** `delivery.contract.complete` (au comptoir) est supprimée : elle double la réception. Ses scénarios sont remplacés par ceux de cette spécification. Cela modifie des scénarios validés du contrat de livraison, ce que le référentiel du jalon Commerce autorise (CLAUDE.md).

## 4. Faits

Aucun nouveau type de fait. Réutilisés : `cargo.container.unloaded`, `delivery.documents.presented`, `delivery.contract.completed`, `delivery.contract.part.settled`, `credit.bill.issued`. Nouvelle intention : `delivery.contract.close_partial` (champ : contrat).

## 5. Tests

| Id | Garantie | Type |
| --- | --- | --- |
| RP-T01 | Déchargement chez le destinataire : contrat clôturé, paiement plein, un seul fait de paiement | exemple |
| RP-T02 | Déchargement ailleurs : contrat inchangé, aucun paiement | exemple |
| RP-T03 | Quantité réduite par dommage : contrat actif, rien payé ; clôture partielle : paiement proportionnel | exemple |
| RP-T04 | Rejeu du journal : un seul paiement ; conservation du crédit | métamorphique |
| RP-T05 | Seconde clôture ou second déchargement : refusé ou sans effet | exemple |

## 6. Question en suspens

Réputation (B7.11) : le référentiel demande qu'elle soit calibrée avec JF ; aucune règle n'est inventée ici. Elle fera l'objet d'une spécification à part.
