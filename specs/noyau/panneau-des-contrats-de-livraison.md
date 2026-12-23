# Composant : panneau des contrats de livraison

- **Statut** : proposée ; remplacée par `specs/noyau/comptoir-et-terminal-commercial.md`, panneau retiré du client le 2026-12-23
- **Date** : 2026-12-09
- **Porte visée** : phase 3, action de livraison depuis le client Godot (dérogation `docs/decisions/2026-11-26-client-godot.md`)
- **Origine** : demande de JF du 2026-12-09 de rendre lisibles les détails d'un contrat accepté et le paiement ; réponses de JF du 2026-12-09 aux questions fermées (le bouton « Refuser » ferme la fenêtre ; le caisson est déposé à l'entrée du vaisseau ; aucune variante de repli du signe du crédit)
- **Suppose** : `specs/noyau/contrats-de-livraison-et-stations-provisoires.md`, `specs/noyau/client-panneaux.md`, `specs/noyau/interaction-cargo-a-bord.md`
- **Complète** : `specs/noyau/client-panneaux.md`, section 3.3, pour la vue `delivery_contracts`
- **Source des règles** : aucune source nouvelle ; présentation et actions de conception

## 1. Objet

Le panneau de la vue `delivery_contracts` montre les contrats de livraison du lieu
courant du personnage et permet de les accepter, d'en présenter le manifeste et de
les terminer. Les règles du contrat, de l'acceptation, du manifeste, de la livraison
et du paiement sont celles de
`specs/noyau/contrats-de-livraison-et-stations-provisoires.md` ; cette
spécification ne définit que ce que le panneau affiche et les intentions qu'il émet.

Le panneau n'est pas une tablette d'objet : il est chargé par la zone d'écran au nom
de la vue, comme tout panneau (`specs/noyau/client-panneaux.md`, section 3.1).

Hors périmètre : l'inspection physique et la saisie (le panneau ne les propose pas),
le refus enregistré d'un contrat (il n'existe pas de fait de refus), les contrats des
autres stations.

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) |
| --- | --- | --- |
| A12 internationalisation | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-internationalisation.md` |
| A15 le client ne reçoit que des croyances | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-frontiere-client.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | vue `delivery_contracts` | conforme à `schemas/views/delivery_contracts.schema.json` |
| entrée | `client/locale/fr.po` | les textes du panneau et les désignations citées par la vue |
| sortie | intention `delivery.contract.accept` | le contrat, le vaisseau et le caisson vide choisi |
| sortie | intention `delivery.documents.present` | le contrat et le manifeste que la vue donne |
| sortie | intention `delivery.contract.complete` | le contrat |
| sortie | écran | une ligne par contrat, et les actions de son statut |

### 3.1 Contenu d'une ligne

Une ligne affiche, dans cet ordre : le numéro du contrat et son statut ; la
désignation du bien et la quantité avec son unité ; le nom de la destination ; le
paiement.

Les désignations viennent de la vue : `good_designation` et `unit` sont des clés de
traduction, `destination_name` est le nom propre fourni par le serveur. Le panneau ne
déduit ni un nom, ni une quantité, ni un montant.

### 3.2 Montant du paiement

Le paiement est un entier dans l'unité indivisible du crédit. Le panneau l'affiche au
moyen de l'échelle que porte la vue (`payment_decimals`), jamais d'une échelle écrite
dans le client : le signe du crédit, ₡ (U+20A1), précède le montant, la partie entière
est groupée par milliers avec une espace insécable (U+00A0), et la partie décimale suit
une virgule. Un montant nul s'affiche avec ses décimales. Il n'existe aucune variante
de repli du signe (réponse de JF du 2026-12-09).

## 4. Actions

| Statut du contrat | Action | Effet |
| --- | --- | --- |
| `available` | Accepter | demande l'acceptation ; le client joint le vaisseau et un caisson vide |
| `accepted`, avec caisson | Présenter les documents | émet `delivery.documents.present` avec les champs de la vue |
| `accepted`, avec caisson | Terminer la livraison | émet `delivery.contract.complete` |

Le panneau n'offre pas d'action de refus d'un contrat. Si une telle action était
ajoutée, elle fermerait le panneau, sans intention ni fait (réponse de JF du
2026-12-09).

Le panneau ne choisit ni vaisseau ni caisson : il émet la demande avec le numéro du
contrat. La zone d'écran qui le porte demande la vue `vessel`, retient le vaisseau du
personnage et le premier de ses caissons de quantité nulle, puis émet
`delivery.contract.accept` ; faute de caisson vide, le client refuse l'acceptation avec
le message `client.delivery.no_container` et n'émet rien.

L'acceptation, le manifeste et la terminaison affichent chacun le message d'attente,
puis le résultat : le texte d'acceptation, ou le motif traduit d'un refus. Le panneau
recharge ensuite la vue des contrats.

## 5. Caisson du contrat

L'acceptation réserve un caisson vide du vaisseau (contrats, DL-T04). Le noyau ne
déplace pas ce caisson : il reste dans la soute du vaisseau. Le personnage le prend
dans la soute et le porte par la porte cargo, comme un caisson ordinaire
(`specs/noyau/interaction-cargo-a-bord.md`) ; c'est là le « caisson déposé à l'entrée du
vaisseau » de la réponse de JF du 2026-12-09. Le panneau n'ajoute ni ne déplace aucun
caisson.

## 6. Invariants

- **PD-I1** Le panneau n'affiche que des champs de la vue et des textes du catalogue ;
  il ne calcule aucune quantité, aucun nom, aucun montant.
- **PD-I2** Aucune chaîne affichable hors du client : ni le noyau ni le serveur ne
  portent de phrase de ce panneau.
- **PD-I3** L'échelle du paiement vient de `payment_decimals` ; le client ne porte ni
  échelle par défaut ni échelle de repli.
- **PD-I4** Le panneau n'émet jamais d'identifiant d'entité de l'équipage : les ordres de
  chargement délégués portent le numéro d'équipier du message `aboard`
  (`specs/noyau/ordres-a-l-equipage.md`, section 3.2).
- **PD-I5** Un refus n'écrit aucun fait : le panneau se borne à afficher le motif reçu.

## 7. Critères d'acceptation

Tests dans `client/tests/`, lancés par `tools/verifier.sh`, et tests bout en bout dans
`crates/client/tests/end_to_end.rs`.

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `PD-T01` | section 3 | Une vue d'exemple affiche une ligne par contrat avec le numéro, la destination, le bien, la quantité, l'unité, le paiement et le statut. | exemple |
| `PD-T02` | section 3.2 | Chaque montant s'affiche avec le signe ₡, l'échelle déclarée, la virgule décimale et le groupe d'espace insécable. | propriété |
| `PD-T03` | section 3 | Une vue non conforme au schéma est refusée, sans affichage partiel. | négatif |
| `PD-T04` | section 4 | Un contrat accepté par le serveur apparaît avec son caisson, et les documents présentés au même tick sont acceptés. | bout en bout |
| `PD-T05` | section 4 | Un ordre de chargement délégué porte un numéro d'équipier, accepté par le serveur, et un numéro inconnu est refusé. | bout en bout |

## 8. Questions ouvertes

Aucune : les trois questions fermées ont reçu leur réponse le 2026-12-09.

## 9. Sources

Aucune source nouvelle ; décisions de présentation et de conception, à valider.
