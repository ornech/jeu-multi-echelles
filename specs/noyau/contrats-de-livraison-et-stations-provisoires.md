# Composant du noyau : contrats de livraison et stations provisoires

- **Statut** : validée par JF le 2026-12-07 ; remplacée par la spécification du bloc B3 du jalon Commerce (`docs/decisions/2026-12-10-jalon-commerce.md`, A3)
- **Date** : 2026-12-07
- **Porte visée** : phase 3, avec réutilisation des composants de cargaison et de crédits
- **Suppose** : `specs/noyau/cargaison.md`, `specs/noyau/credits-et-achats.md`, `specs/noyau/vol-et-carburant.md`
- **Complète** : `docs/decisions/2026-12-02-dechargement-caissons-cargo.md` et
  `docs/decisions/2026-12-08-contrats-autonomes-et-transports.md`
- **Source des règles** : aucune ; DÉCISION DE CONCEPTION

## 1. Objet

Permettre à un personnage de prendre dans une station un contrat local de transport, de charger la marchandise prévue, de l'acheminer vers la station destinataire et de recevoir le paiement prévu lorsque la livraison est acceptée.

Le composant fournit aussi un plan provisoire aux stations dont aucun plan n'est déclaré. Ce plan représente une salle de contrôle de police, une rue et une boutique logistique. Il ne remplace jamais le plan déclaré d'une station.

Les contrats de livraison ne sont pas des achats. Le transporteur ne devient pas propriétaire du contenu confié ; il en a la garde jusqu'à la livraison, à l'échec du contrat ou à une saisie.

## 2. Périmètre

Le composant traite :

- les contrats déclarés dans les données d'une station ;
- la consultation locale des contrats ;
- l'acceptation et l'affectation d'un contrat à un personnage et à son vaisseau ;
- le manifeste associé à la cargaison ;
- le contrôle documentaire à l'arrivée ;
- la décision d'une inspection physique par la police ;
- la tolérance de quantité propre à chaque bien ;
- la livraison acceptée, l'échec et le paiement au compte personnel ;
- le plan provisoire des stations sans plan.

Il ne traite pas encore :

- la vente libre de marchandises ;
- les contrats visibles à distance ;
- la douane générale, les marchandises interdites ou la contrebande ;
- les amendes, procès ou peines ;
- la probabilité d'une inspection ;
- les contrats calculés automatiquement par les stocks ;
- la géométrie détaillée de la police ou de la boutique.

## 3. Données

### 3.1 Contrat

Chaque contrat déclaré porte :

| Champ | Contenu |
| --- | --- |
| identifiant | contrat unique |
| station d'offre | station où le contrat est consultable |
| station destinataire | lieu où la livraison doit être faite |
| bien | bien unique du caisson |
| quantité prévue | quantité entière |
| paiement | montant entier en millièmes de crédit |
| échéance | instant du monde, si le contrat en déclare une |
| statut | disponible, accepté, livré, échoué, saisi |

Un contrat publié déclare aussi, lorsqu'il est soumis au cycle autonome :

- son instant de publication ;
- sa limite d'acceptation ;
- son instant d'expiration ;
- les paramètres de sélection de son prestataire PNJ.

Un contrat T0 sans ces champs est un engagement déjà existant et n'attend pas
une attribution autonome.

Un contrat est une donnée de contenu et ne crée pas de crédit à sa déclaration.

### 3.2 Tolérance du bien

Chaque bien déclare une `delivery_tolerance` entière, positive ou nulle, dans son unité indivisible.

Une quantité inspectée est conforme si :

```text
valeur_absolue(quantité_réelle - quantité_déclarée) <= delivery_tolerance
```

La tolérance ne modifie ni la quantité du contrat ni le paiement. Elle détermine seulement si l'inspection physique accepte la quantité.

### 3.3 Plan provisoire

Une station sans plan déclaré reçoit la référence de plan `provisional_station_base`. Ce plan contient les sections suivantes, dans cet ordre d'accès :

1. `police_control` : salle de contrôle de police ;
2. `street` : rue de circulation ;
3. `delivery_shop` : boutique logistique donnant accès aux contrats locaux.

Le plan est une donnée de présentation et d'accès. Il ne crée ni police, ni contrat, ni marché.

## 4. Contrats et cargaison

### 4.1 Consultation

Un personnage ne consulte que les contrats dont la station d'offre est son lieu actuel. Le serveur renvoie les identifiants et les champs autorisés ; le client ne déduit aucun contrat.

### 4.2 Acceptation

Une acceptation est refusée si :

- le contrat est inconnu ou n'est plus disponible ;
- le personnage n'est pas à la station d'offre ;
- le vaisseau n'est pas amarré à cette station ;
- la capacité disponible ne permet pas le caisson ;
- le personnage possède déjà le contrat ;
- le contrat n'est plus dans sa période d'acceptation.

Une acceptation valide réserve un caisson et associe le contrat au personnage et au vaisseau. Le contenu appartient au donneur du contrat pendant le transport.

Le manifeste porte au minimum :

- le contrat ;
- la station destinataire ;
- le bien ;
- la quantité déclarée ;
- le caisson concerné.

Toute modification ultérieure du manifeste est refusée par le noyau.

### 4.3 Livraison

Une livraison n'est possible que :

- au quai de la station destinataire ;
- avec le caisson associé au contrat ;
- si le contrat est encore accepté ;
- si le manifeste est présenté au contrôle.

Le contrôle documentaire compare le contrat et le manifeste. Il porte sur la station destinataire, le bien et la quantité déclarés.

Si les documents sont irréguliers, la livraison n'est pas acceptée et une inspection physique est obligatoire. Cette inspection ne transforme pas automatiquement l'irrégularité documentaire en saisie : la suite relève de la décision de police prévue par les données de la juridiction.

Si les documents sont réguliers, la police peut décider une inspection physique. Cette décision est une intention d'un agent de police, et non une conséquence cachée du chargement.

Lors d'une inspection physique :

- un bien différent du bien déclaré constitue une infraction juridique ;
- une quantité dans la tolérance du bien est conforme ;
- une quantité au-delà de cette tolérance est physiquement non conforme.

La présente spécification constate l'infraction ou la non-conformité. La procédure de saisie, de retenue, d'amende ou de poursuite est une règle de police distincte.

Une livraison conforme valide le contrat, transfère le contenu au stock de la station destinataire et crédite le compte personnel du personnage du paiement fixe du contrat. Le caisson vide reste à bord conformément aux règles de cargaison.

## 5. Échec et saisie

Un contrat échoue sans paiement si son échéance est dépassée ou si la police refuse définitivement la livraison.

Une cargaison saisie ne peut pas être livrée par le contrat initial. Lorsque la police saisit une cargaison dont l'inspection a établi la non-conformité, la station devient propriétaire de son contenu. Le transfert de propriété, le compte bénéficiaire et la conservation sont produits par le fait de saisie ; aucune propriété ne change sans ce fait.

## 6. Compte personnel

Le paiement exige un compte de crédits personnel lié au personnage. Ce compte est distinct des caisses de stations et des comptes d'organisations.

L'ouverture, l'unité, le solde initial et les motifs comptables de ce compte doivent être déclarés dans une spécification de comptes personnels. Le contrat ne peut pas créditer un compte absent.

Le paiement est un transfert :

- le compte du donneur du contrat est débité ;
- le compte personnel du personnage est crédité ;
- le montant est le montant fixe du contrat ;
- aucun paiement n'est produit pour un contrat échoué ou une livraison refusée.

## 7. Faits proposés

Nature `world`, version 1, sans texte affichable :

| Type | Effet |
| --- | --- |
| `delivery.contract.declared` | rend un contrat disponible dans une station |
| `delivery.contract.scheduled` | associe les échéances autonomes de publication, d'attribution et d'expiration |
| `delivery.contract.acceptance.due` | rend traitable l'échéance d'attribution PNJ |
| `delivery.contract.publication.deferred` | signale pourquoi une publication est différée |
| `delivery.contract.attribution.deferred` | signale pourquoi une attribution n'a pas abouti |
| `delivery.contract.expired` | clôt un contrat disponible non attribué |
| `delivery.contract.accepted` | associe un contrat, un personnage, un vaisseau et un caisson |
| `delivery.documents.presented` | présente le manifeste à la station destinataire |
| `delivery.inspection.requested` | demande l'inspection physique décidée par la police |
| `delivery.inspection.completed` | constate la conformité, l'écart de quantité ou le bien différent |
| `delivery.cargo.seized` | transfère le contenu non conforme à la station après décision de saisie |
| `delivery.contract.completed` | valide la livraison et déclenche le paiement |
| `delivery.contract.failed` | clôt le contrat sans paiement |

Les faits de paiement et de transfert de biens réutilisent les faits définis par les composants de crédits et de cargaison. Aucun fait ne porte de chaîne affichable.

## 8. Invariants

- **DL-I1** Un contrat accepté appartient à un seul personnage et un seul vaisseau.
- **DL-I2** Un caisson engagé dans un contrat ne peut pas être engagé dans un second contrat.
- **DL-I3** Une livraison n'est valide qu'au destinataire déclaré.
- **DL-I4** Une livraison acceptée produit exactement un paiement ; une livraison refusée ou échouée n'en produit aucun.
- **DL-I5** La tolérance est propre au bien, entière et ne modifie jamais la quantité contractuelle.
- **DL-I6** Un contrat consulté à distance n'est jamais visible par une simple consultation locale.
- **DL-I7** Une station avec un plan déclaré n'utilise pas le plan provisoire.
- **DL-I8** Le rejeu complet et le rejeu depuis instantané donnent les mêmes contrats, affectations, inspections et paiements.
- **DL-I9** Une saisie ne transfère la propriété qu'après une inspection ayant établi une non-conformité.
- **DL-I10** Un contrat autonome non attribué expire à son échéance et refuse ensuite toute acceptation.
- **DL-I11** Un caisson ou un vaisseau attribué à un contrat ne peut pas être attribué à un second contrat.
- **DL-I12** Une cargaison absente du vaisseau au moment de la livraison ne peut pas produire `delivery.contract.completed`.

## 9. Critères d'acceptation proposés

| Id | Test |
| --- | --- |
| DL-T01 | Une station sans plan reçoit le plan provisoire avec la salle de police, la rue et la boutique dans cet ordre. |
| DL-T02 | Une station possédant un plan déclaré conserve ce plan et n'hérite pas du plan provisoire. |
| DL-T03 | Un personnage voit uniquement les contrats locaux de la station où il se trouve. |
| DL-T04 | L'acceptation réserve un caisson et associe le contrat au personnage et au vaisseau. |
| DL-T05 | Un contrat accepté ne peut pas être affecté à deux caissons ou deux vaisseaux. |
| DL-T06 | Des papiers réguliers permettent le contrôle documentaire sans inspection physique automatique. |
| DL-T07 | Des papiers irréguliers imposent une inspection physique et refusent la livraison tant qu'elle n'est pas terminée. |
| DL-T08 | Une quantité dans la tolérance du bien est conforme ; une quantité hors tolérance ne l'est pas. |
| DL-T09 | Un bien physique différent du bien déclaré est constaté comme infraction juridique. |
| DL-T10 | Une saisie après inspection transfère le contenu à la station et clôt le contrat sans paiement. |
| DL-T11 | Une livraison conforme crédite le compte personnel du montant exact du contrat et transfère le contenu au destinataire. |
| DL-T12 | Une livraison refusée ou un contrat échoué ne crédite aucun compte. |
| DL-T13 | Le rejeu complet et le rejeu depuis instantané produisent le même état et le même fait suivant. |
| DL-T14 | Un contrat autonome non attribué expire à son échéance et refuse ensuite toute acceptation. |
| DL-T15 | Deux contrats concurrents ne peuvent pas réserver le même caisson ou le même vaisseau. |
| DL-T16 | Le tirage d'attribution PNJ est identique au rejeu et ne dépend pas d'une observation. |
| DL-T17 | Un transport attribué conserve son vaisseau, son caisson, son origine, sa destination et ses échéances de vol. |

## 10. Simplifications provisoires

| Identifiant | Simplification | Remplacée par |
| --- | --- | --- |
| `local_contract_offers` | seuls les contrats de la station actuelle sont visibles | modèle des connaissances et offres transmises |
| `fixed_delivery_payment` | le paiement est fixe et inscrit dans le contrat | prix, négociation et obligations |
| `declared_contract_data` | les contrats sont déclarés dans les données | génération par stocks, besoins et organisations |
| `inspection_without_probability` | la décision d'inspection est fournie par une intention de police | règle probabiliste sourcée de contrôle |

## 11. Sources et inspiration

Aucune source réelle ne fonde une règle dans cette proposition. Des œuvres de hard-SF, notamment *The Expanse*, ont servi d'inspiration fictionnelle provisoire pour l'association entre stations, flux de ressources, manifestes, contrôles et contrats de transport. Ces éléments ne constituent pas une source vérifiée du monde.
