# Composant du noyau : contractualisation des livraisons (bloc B3)

- Statut : validée par JF le 2026-12-10
- Date : 2026-12-10
- Code : non commencé
- Porte visée : phase 3 bis (Commerce), étape 2 de l'ordre A9 de `docs/decisions/2026-12-10-jalon-commerce.md`
- Remplace `specs/noyau/contrats-de-livraison-et-stations-provisoires.md` pour le cycle du contrat (A3) ; l'ancienne spécification et son `.feature` ne sont pas modifiés
- Suppose : `specs/noyau/socle-monetaire-des-contrats.md` (paiement, validé le 2026-12-10), `specs/noyau/comptes-des-proprietaires.md`, `specs/noyau/conservation.md`
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION (réponses de JF du 2026-12-10)

## 1. Objet

Un contrat de livraison est aujourd'hui indivisible : un transporteur prend tout ou rien, sans engagement de sa part et sans conséquence s'il ne livre pas. Ce module rend le contrat fractionnable, y attache une caution, une échéance et une pénalité, et fait réagir le monde seul au retard.

## 2. Périmètre

Dans le périmètre :

- l'offre de contrat et son fractionnement en contrats fils indépendants ;
- la caution exigée à l'acceptation, fixée par l'organisation qui contrôle le lieu d'offre ;
- l'échéance, le retard, le défaut et la pénalité ;
- l'adaptation du cycle autonome (attribution à un transporteur PNJ) au fractionnement.

Hors périmètre :

- la négociation du prix et des marges (A10), dans un module distinct ;
- la réputation du transporteur (A12) ;
- le contrôle de police (B7) et la procédure de saisie ;
- la manutention et le conteneur standard (B5) ;
- le paiement lui-même, déjà décrit par le socle monétaire.

## 3. Règles

### 3.1 Offre et contrats fils

Une offre porte : station d'offre, station destinataire, bien, quantité totale Q, délai de livraison, instant d'expiration de l'offre. Elle reste « disponible » tant que sa quantité restante est positive et que l'offre n'a pas expiré.

Une acceptation porte une quantité q. Elle crée un contrat fils indépendant. La quantité acceptée respecte :

- q ≤ quantité restante de l'offre ;
- q ≤ capacité disponible du vaisseau (contrôle déjà décrit au §4.2 de l'ancienne spécification, conservé) ;
- q ≥ quantité minimale de catalogue, sauf si q est exactement la quantité restante.

Le contrat fils porte sa propre quantité, son propre paiement (q × tarif de fret, socle monétaire §3.3), sa propre caution, sa propre échéance et son propre statut. Le sort d'un fils (livré, en retard, en défaut) n'a aucun effet sur les autres fils ni sur l'offre. À l'expiration de l'offre, la quantité restante est annulée ; les fils déjà acceptés continuent.

Le tarif de fret, par unité transportée, est celui de la paire de zones de fret (zone de la station d'offre, zone de la station destinataire), lu dans les deux sens. À défaut de zone ou de tarif déclaré, le tarif de catalogue du bien s'applique.

À la livraison, après la commission du comptoir, le transporteur paie à la station d'arrivée les frais du trajet (propergol et escale), au prorata de la quantité livrée sur une charge complète, puis la part de l'équipage, prise sur ce qui reste. Cette part n'est due que si quelqu'un sert à bord en plus du transporteur ; elle se partage à parts égales entre ces personnes : un joueur invité reçoit la sienne sur son compte, celle des autres revient à la station d'arrivée (réponse de JF du 2026-12-24). Les frais d'une charge complète, la charge complète (30 000 kg, CHOIX FICTIF provisoire) et la part de l'équipage viennent de la paire de zones ; ensemble, ils ne dépassent jamais le paiement reçu.

L'identifiant d'un fils est tiré du compteur d'identifiants générés du noyau (déterministe, mais non prévisible par le client).

### 3.2 Caution

La caution est exigée par l'organisation qui contrôle le lieu d'offre (`PlaceControl`, glossaire). Son profil de caution est une donnée de cette organisation : taux de caution, en millièmes du paiement du fils. Un taux nul signifie qu'aucune caution n'est exigée.

La caution = paiement du fils × taux de l'organisation de contrôle du lieu d'offre, entier arrondi à l'inférieur.

- Les zones sans caution existent (organisation au taux nul, par exemple des pirates) ; une organisation plus grande exige en principe une caution plus forte. C'est une propriété des données initiales, pas une règle du code.
- La caution est prélevée sur le compte du bénéficiaire de l'acceptation (personnage, ou organisation propriétaire du vaisseau pour un PNJ) et bloquée : elle n'est plus dépensable mais reste comptée dans le total des crédits.
- Un transporteur dont le solde disponible est inférieur à la caution voit son acceptation refusée (`delivery_insufficient_deposit`). Dans une zone sans caution, le défaut de fonds ne bloque rien.

La caution est le plafond de ce que le transporteur peut perdre par contrat fils.

### 3.3 Échéance, retard, défaut

À l'acceptation, l'échéance du fils = instant d'acceptation + délai de livraison de l'offre.

- Avant l'échéance : le fils est « accepté ».
- Après l'échéance : le fils est « en retard » ; la livraison reste possible et payée normalement.
- Au-delà d'un délai de retard maximal de catalogue : le fils est « en défaut », il se clôt et refuse toute livraison.

Le passage en retard et en défaut est déclenché par le monde, sans action d'un joueur (échéances autonomes, comme l'expiration actuelle).

### 3.4 Pénalité

À la livraison d'un fils en retard : pénalité = min(caution, taux de pénalité × nombre de périodes de retard entamées × paiement du fils). Le taux de pénalité et la durée d'une période sont des valeurs de catalogue.

La pénalité est prélevée sur la caution ; le reste de la caution est rendu. Au défaut : toute la caution est perdue. Livraison à l'heure : caution rendue entière.

La pénalité est versée à la station destinataire, qui est le payeur du contrat. La station reste ainsi la seule contrepartie du fils.

Dans une zone sans caution, la pénalité est donc nulle : le retard n'a pas d'autre sanction que le défaut (pas de paiement).

### 3.5 Cycle autonome

Une station à découvert (stock inférieur à sa réserve cible augmentée du besoin de ses industries, commandes en cours déduites) publie autant d'offres que nécessaire, chacune d'un chargement de transporteur au plus. Les fournisseurs sont pris par coût livré croissant (prix du bien chez le fournisseur + tarif de fret), le suivant n'étant sollicité que lorsque l'excédent du précédent est épuisé. La publication s'arrête quand le besoin est couvert, quand il n'y a plus d'excédent ou quand le solde de la station ne couvre plus le paiement.

Un transporteur PNJ candidat accepte q = min(capacité, quantité restante, stock de la station d'offre non promis). Le stock promis est celui des contrats fils acceptés dont le caisson n'est pas encore chargé ; un stock libre inférieur à la quantité minimale n'est pris que s'il couvre le reste de l'offre. Le chargement vérifie à nouveau le stock : un stock de station n'est jamais négatif. Plusieurs PNJ peuvent ainsi se partager une offre. Il paie la caution depuis le compte de son organisation propriétaire ; s'il ne la couvre pas, la candidature est écartée.

Les candidats sont les transporteurs PNJ libres dont le caisson est vide, le plus proche d'abord :

- ceux de la station d'offre, puis ceux des autres stations, à quai ou en attente, qui viennent à vide si un dock compatible y est libre et n'est pas déjà destiné à un autre transporteur en route ;
- chacun fait le plein avant chaque départ, réduit son accélération si son réservoir ne suffit pas, saute quand aucune accélération ne suffit (`saut-et-emergence.md`, règle 8), et est écarté s'il ne peut pas arriver ou pas dans le délai de livraison.

La candidature n'est enregistrée que si le transporteur est retenu. Le monde n'attribue rien avant l'échéance d'acceptation, qui est le temps laissé aux joueurs. Une offre non couverte est ensuite retentée à intervalles réguliers, 24 fois au plus dans sa fenêtre (DÉCISION DE CONCEPTION, provisoire), et chaque fois qu'un transporteur chargé libère un dock de la station d'offre, les offres les plus anciennes d'abord.

## 4. Faits proposés

| Type | Émetteur | Rôle |
|---|---|---|
| `delivery.contract.part.accepted` | validateur d'intentions | crée le fils : offre, quantité, paiement, caution, échéance |
| `delivery.contract.part.late` | moteur du monde | fils passé en retard |
| `delivery.contract.part.defaulted` | moteur du monde | fils clos en défaut |
| `delivery.contract.part.settled` | moteur du monde | caution rendue, pénalité prélevée, à la livraison |
| `delivery.freight_zone.assigned` | import de l'état zéro | zone de fret d'une station : station, zone |
| `delivery.zone_tariff.declared` | import de l'état zéro | tarif d'une paire de zones : première zone, seconde zone, tarif, frais du trajet, charge complète, part de l'équipage |

Le blocage de la caution et sa restitution passent par le mécanisme de facture existant ; la forme exacte (compte de séquestre ou réserve sur le compte) est un choix technique du plan de code. Aucun fait existant n'est modifié.

## 5. Invariants

- BC-I1 : la somme des quantités des fils d'une offre ne dépasse jamais Q.
- BC-I2 : paiement d'un fils = q × tarif de fret ; la somme des paiements des fils de l'offre est exactement proportionnelle à la somme des quantités.
- BC-I3 : le total des crédits est inchangé par une acceptation, une restitution, une pénalité ou un défaut.
- BC-I4 : la pénalité ne dépasse jamais la caution.
- BC-I5 : un fils en défaut ne produit aucun paiement.
- BC-I6 : un fils ne dépend d'aucun autre fils ; même racine de hasard, mêmes faits, mêmes soldes (reproductibilité).

## 6. Critères d'acceptation

Scénarios proposés dans `specs/noyau/contractualisation.feature`, à déplacer dans `crates/kernel/tests/features/` après validation.

## 7. Simplifications provisoires

- Quantité minimale, délai de retard maximal, taux de pénalité, durée de période et taux de caution des organisations : valeurs de catalogue, statut CHOIX FICTIF, provisoires. Phénomène qui les remplacera : assurance, cautionnement et jurisprudence propres à chaque juridiction, formés par le monde (relations entre organisations, réputation A12). Champ `provisoire` dans les données ; étiquette `@simplification` dans le `.feature`.
- Pénalité versée à la station destinataire seule.
- Frais de trajet comptés au prorata d'une charge complète de référence, et non selon le voyage réel (CHOIX FICTIF, provisoire) : un vaisseau qui part à moitié vide ne paie que la moitié du trajet. Phénomène qui les remplacera : achat réel du propergol, droits d'escale et solde de l'équipage.
- Tarif de fret fixe par paire de zones (CHOIX FICTIF, provisoire). Phénomène qui le remplacera : coût réel du trajet (distance du moment, propergol, équipage) et concurrence entre transporteurs.

## 8. Choix validés par JF (2026-12-10)

- Pénalité plafonnée à la caution, sans dette au-delà ; en zone sans caution, le retard ne coûte rien, seul le défaut prive du paiement.
- Pénalité et caution perdue versées à la station destinataire.
- Taux de caution : donnée posée à la main par organisation, sans mesure de taille.
- Les marges des organisations relèvent de la négociation (A10), module distinct.
