# Composant du noyau : service de dépannage

- Statut : validée par Claude sur délégation de JF du 2026-11-29, accord compris pour les scénarios de la section 7
- Date : 2026-11-29
- Porte visée : aucune en propre ; dernier module du secours
- Met en œuvre `docs/decisions/2026-11-29-secours-payant.md` et `docs/decisions/2026-11-29-deroulement-du-secours.md` (acceptées)
- Suppose : `specs/noyau/appels-de-detresse.md`, `specs/noyau/rendez-vous.md`, `specs/noyau/reprise-et-remorquage.md`, `specs/noyau/comptes-des-proprietaires.md`
- Remplace, pour un porteur, la simplification `no_rescue` de `specs/noyau/service-de-ravitaillement.md`
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION
- Code : fait le 2026-11-29 (DE-T01 à T11, scénarios DE-S1 à S5, marqués validés par JF)
- Mise à jour du 2026-12-24 : plein demandé en vol par un joueur (section 3.11), `docs/decisions/2026-12-24-ravitaillement-en-vol.md` (proposée)
- Mise à jour du 2026-12-26 : vaisseau retenu devant un astre (section 3.12), `docs/decisions/2026-12-26-freinage-de-secours.md` (proposée)

## 1. Objet

Répondre sans joueur aux appels de détresse : un **dépanneur** à sa base rejoint le vaisseau qui appelle, lui transfère du carburant ou le remorque, le ramène à la base, lève l'appel et facture son propriétaire.

Exemple : la Navette tombe à sec entre Mars et Deimos. Le dépanneur part de la station de Deimos, la rejoint, lui transfère de quoi arriver et rentre ; la Navette rentre de son côté. La société de dépannage facture 10 crédits par kilogramme brûlé par son vaisseau ou livré.

Hors périmètre : abordage ; réparation ; choix ou refus du propriétaire ; réception des appels selon la distance ; plusieurs dépanneurs sur une mission ; secours d'un dépanneur ; remboursement d'une dette ; carte, tableau de bord, journal de bord et client.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| le monde vit sans les joueurs | `CLAUDE.md`, contexte |
| le canal transporte des faits ; le moteur calcule les conséquences | `CLAUDE.md` |
| noyau déterministe, sans flottant | `CLAUDE.md` ; `specs/noyau/outillage-du-depot.md` |
| conservation du carburant et des crédits | `specs/noyau/conservation.md`, CO-I1, CO-I2 |
| faits liés à l'argent conservés | `docs/decisions/2026-11-27-faits-conserves-et-acces-du-joueur.md` |
| aucune donnée du monde dans le code ; aucune chaîne affichable (A12) | décisions correspondantes |

## 3. Comportement

### 3.1 Données

Un **service de dépannage** relie un vaisseau (le **dépanneur**) à sa **base**.

Fichier `data/monde-reference/service_de_depannage.json`, une ligne par service :

| Champ | Contenu |
| --- | --- |
| `vaisseau` | le dépanneur ; au plus un service par vaisseau |
| `base` | un lieu rattaché à un corps |
| `acceleration` | accélération de vol voulue, mm/s², entier positif |
| `prix_du_carburant` | millièmes de crédit par kilogramme, entier positif ou nul |
| `marge_de_carburant` | pour mille ajoutés au carburant nécessaire au retour, entier positif ou nul |
| `duree_du_plein` | millisecondes passées à couple pour un plein demandé (section 3.11), facultatif ; absent, le plein est immédiat |
| `statut`, `source` | des valeurs de la ligne |

Vue 17, « dépannage », du modèle de données : association DÉPANNER entre un vaisseau et sa base.

La table `nature_de_detresse` reçoit la colonne `reponse` : `transfert`, `remorquage` ou `aucune`.

| Nature | Réponse |
| --- | --- |
| panne sèche | transfert |
| panne d'un système, fuite de la coque, panne de communication | remorquage |
| abordage | aucune |

Monde de référence (CHOIX FICTIF, sauf mention) :

- une organisation de dépannage, `depannage_de_deimos`, avec une caisse de 0 crédit ;
- son vaisseau, `DEP-0001`, nommé « Entraide », de la classe, des systèmes et des modules de la Navette, sans caisson, plein de 24 000 kg, à quai à la station de Deimos ;
- son service : base à la station de Deimos, accélération 9 810 mm/s² (DÉCISION DE CONCEPTION), prix 10 000, marge 100.

Les réponses entrent à l'amorçage avec les natures ; les services après les services de ravitaillement, par identifiant de vaisseau. En production, seul l'amorçage les déclare.

### 3.2 Faits

Genre `world`, émetteur : moteur du monde, version 1. Aucune règle n'émet ces faits.

| Type | Champs | Origine |
| --- | --- | --- |
| `rescue.response.defined` (définition) | code de la nature, réponse (1 transfert, 2 remorquage), motif de création | amorçage |
| `rescue.service.declared` | vaisseau, base, accélération, prix, marge, durée du plein (facultative) | amorçage, scénario |
| `rescue.mission.started` | dépanneur, vaisseau secouru, réponse (3 : plein demandé) | composant |
| `vessel.refuel.requested` | vaisseau | intention d'un joueur |

Les valeurs 1 et 2 sont une convention entre le chargeur et le noyau. Une nature sans réponse ne reçoit pas de définition.

Le composant écrit ensuite les faits existants, qui gardent leurs contrôles : `vessel.engine.cut`, `vessel.rendezvous.programmed`, `vessel.fuel.transferred`, `vessel.resumption.programmed`, `vessel.tow.programmed`, `vessel.distress.cancelled`, `credit.bill.issued` et `vessel.refuel.completed`. Chacun a pour cause le fait qui l'a déclenché.

### 3.3 Appel en attente et dépanneur libre

Un appel est **en attente** quand toutes ces conditions tiennent :

- sa nature a une réponse ;
- le vaisseau qui appelle n'est pas un dépanneur ;
- aucun joueur ne le commande : il demande lui-même du carburant (section 3.11) ;
- aucune mission ne le vise ;
- il est **en vol** ou **à la dérive**.

Un vaisseau à quai, en approche, à couple ou remorqué ne reçoit aucune mission.

Un dépanneur est **libre** quand il est à quai à sa base et n'a pas de mission.

Les appels en attente sont examinés, une fois les autres faits du tick écrits et avant les services de ravitaillement, aux ticks où : un appel est déclaré ; un dépanneur redevient libre ; un vaisseau qui appelle change d'état. Ils sont servis par heure d'appel, puis par identifiant de vaisseau.

### 3.4 Choix du dépanneur

Un dépanneur libre est **capable** quand, calculée à l'heure du départ, toute la mission tient :

1. le rendez-vous est possible (`specs/noyau/rendez-vous.md`, section 3.4) sans panne sèche ; un vaisseau en vol est pris à la dérive qu'il aurait en coupant sa propulsion à cette heure ;
2. pour un **transfert** : la quantité de la section 3.5 tient dans le réservoir du vaisseau secouru et dans ce qui reste au dépanneur ; il reste ensuite au dépanneur au moins 1 kg et de quoi rentrer à la base ;
3. pour un **remorquage** : le carburant restant du dépanneur est d'au moins 1 kg et couvre le retour à la base avec la masse des deux vaisseaux.

Parmi les dépanneurs libres et capables, est choisi celui dont le rendez-vous s'achèverait le plus tôt ; à égalité, le plus petit identifiant. Sans dépanneur capable, l'appel attend ; l'appel suivant est examiné.

Chaque vol d'une mission se fait à la plus petite de deux accélérations : celle du service, ou le maximum permis à la masse de départ.

### 3.5 Carburant transféré

La quantité **à bord au départ du retour** est la plus petite quantité, au moins égale au contenu du réservoir, qui couvre le carburant de la reprise vers la base augmenté de la marge, arrondi vers le haut. La reprise est calculée avec la masse que donne cette quantité.

La quantité transférée est la différence avec le contenu. Nulle, aucun transfert n'est écrit.

### 3.6 Déroulement

| Moment | Faits écrits par le composant, dans l'ordre, au même tick |
| --- | --- |
| départ | `rescue.mission.started` ; coupure du vaisseau secouru s'il est en vol ; rendez-vous du dépanneur |
| fin du rendez-vous, transfert | transfert ; reprise du dépanneur vers la base ; reprise du vaisseau secouru vers la base |
| fin du rendez-vous, remorquage | remorquage vers la base |
| amarrage du vaisseau secouru à la base | levée de l'appel s'il en émet un ; facture |
| amarrage du dépanneur à sa base | plein complet du dépanneur, s'il reste de la place |

La mission finit quand le vaisseau secouru a été traité à la base et que le dépanneur y est à quai, plein fait.

Un appel levé ou changé en cours de mission ne change pas la mission.

### 3.7 Facture

Pour un appel de détresse, montant = (carburant brûlé par le dépanneur à l'aller + carburant de son retour + carburant transféré) × prix du service.

Le carburant du retour est celui que le vol du dépanneur brûle, fixé à son départ : la facture peut précéder l'arrivée du dépanneur.

Débiteur : le propriétaire du vaisseau secouru. Créancier : le propriétaire du dépanneur. Aucune facture n'est écrite quand ils sont les mêmes, quand le débiteur n'a pas de caisse ou quand le montant est nul. Le fait `credit.bill.issued` est ajouté aux sortes de faits conservées.

### 3.8 Abandon

Une mission est **abandonnée** quand l'un de ses deux vaisseaux reçoit un fait de vol qu'aucune cause ne porte (injecté par une source), ou tombe à sec. Plus aucun fait n'est écrit pour elle, sans facture. L'appel, s'il dure, redevient en attente. Un dépanneur n'est de nouveau libre qu'à quai à sa base.

### 3.9 Refus

Un fait refusé ne change ni l'état ni le FactLog ; à l'amorçage, il annule le lancement.

| Code | Fait | Cas |
| --- | --- | --- |
| `unknown_reason` | réponse | motif de création non défini |
| `rescue_unknown_nature` | réponse | nature non définie |
| `rescue_response_exists` | réponse | la nature a déjà une réponse |
| `rescue_bad_response` | réponse | ni 1 ni 2 |
| `rescue_unknown_vessel` | service | vaisseau non immatriculé |
| `rescue_service_exists` | service | le vaisseau a déjà un service de dépannage |
| `rescue_has_supply_service` | service | le vaisseau a un service de ravitaillement |
| `rescue_unknown_station` | service | base non créée |
| `rescue_unattached_station` | service | base sans corps |
| `rescue_no_account` | service | le propriétaire du vaisseau n'a pas de caisse |
| `rescue_bad_value` | service | accélération nulle ou négative ; prix ou marge négatifs |

### 3.10 État et requêtes

Services, propriétaires des vaisseaux, réponses et missions en cours font partie de l'état et de l'instantané. Le composant n'ajoute aucune requête.

### 3.11 Plein demandé en vol

Le capitaine d'un vaisseau en vol ou à la dérive, au poste de pilotage, demande un ravitailleur par DATA LINK. Le ravitailleur est un dépanneur : même service, même choix (section 3.4), une mission à la fois.

**Offre.** Tant qu'un dépanneur libre peut servir le vaisseau, le pilote voit l'heure d'arrivée, la quantité et le prix, calculés à l'instant affiché. Quantité : la place libre du réservoir, dans la limite de ce que le dépanneur peut donner en gardant de quoi rentrer, marge comprise.

**Demande.** Refusée dans ces cas, sans fait écrit :

| Code | Cas |
| --- | --- |
| `departure.not_at_console` | le personnage n'est pas au poste de pilotage |
| `departure.refuelling` | un plein est déjà demandé ou en cours |
| `departure.not_in_flight` | le vaisseau n'est ni en vol ni à la dérive |
| `departure.full_tank` | le réservoir est plein, carburant déjà brûlé par le vol en cours déduit |
| `departure.no_tanker` | aucun dépanneur libre et capable autour du même corps central |

**Déroulement.**

| Moment | Faits écrits par le composant |
| --- | --- |
| départ | `rescue.mission.started` ; coupure du vaisseau s'il est en vol ; rendez-vous du dépanneur |
| fin du rendez-vous | aucun : le dépanneur reste à couple pendant la durée du plein |
| fin du plein | transfert ; reprise du dépanneur vers sa base ; levée d'un éventuel appel pour panne sèche ; facture |
| retour du dépanneur | plein complet du dépanneur |

De la demande à la fin du plein, le vaisseau dérive et tout départ est refusé (`departure.refuelling`). Le vaisseau ravitaillé reste ensuite où il est : son pilote reprend sa route.

**Facture.** Montant = carburant transféré × prix du service ; le trajet reste à la charge du transporteur. Une somme supérieure au solde devient une dette, comme pour toute facture (`specs/noyau/credits-et-achats.md`).

Un dépanneur ne prend aucun contrat de fret.

### 3.12 Vaisseau retenu devant un astre

Au fait `vessel.ground.avoided` (`specs/noyau/pilotage-auto-manuel.md`, 4.5), au même tick :

1. l'appel en cours du vaisseau est levé, qu'il ait freiné seul ou non ;
2. le dépanneur en route vers lui, ou à couple sans avoir fini, est rappelé : coupure, puis reprise vers sa base. Une mission pas encore partie est abandonnée. Aucune des deux n'est facturée ;
3. si un remorqueur a retenu le vaisseau, son propriétaire paie le carburant que le vaisseau aurait brûlé × prix du service basé au lieu d'arrivée, à défaut du premier service. Le reste devient une dette. Sans service au monde, rien n'est dû.

## 4. Simplifications

| Identifiant | Simplification (provisoire) | Remplacée par |
| --- | --- | --- |
| `immediate_reception` | l'appel est reçu aussitôt, à toute distance | les réseaux et les délais de communication |
| `automatic_acceptance` | le propriétaire ne choisit ni ne refuse | les ordres et la délégation |
| `no_boarding_response` | personne ne répond à un abordage | les forces de sécurité |
| `free_rescuer_refuel` | le dépanneur fait le plein sans prix ni durée | le carburant comme bien du marché |
| `no_repair` | un vaisseau remorqué repart sans réparation | la réparation |
| `unbilled_without_account` | un propriétaire sans caisse n'est pas facturé | les caisses de tous les propriétaires |
| `no_refuel_cancellation` | un plein demandé ne s'annule pas | l'annulation d'une mission |
| `unrescued_rescuer` | personne ne secourt un dépanneur | plusieurs sociétés de dépannage |

S'ajoutent celles des appels, du rendez-vous, du remorquage et des factures.

## 5. Invariants

- **DE-I1** Un dépanneur a au plus une mission ; un vaisseau est visé par au plus une mission.
- **DE-I2** Les bilans du carburant et des crédits tiennent à travers les missions.
- **DE-I3** Sans fait injecté, aucune mission ne finit en panne sèche : chacune ramène les deux vaisseaux à la base.
- **DE-I4** Sans fait injecté, chaque mission finie a au plus une facture, du montant de la section 3.7.
- **DE-I5** Mêmes faits, mêmes missions, au rejeu complet comme depuis un instantané.
- **DE-I6** Un monde sans service de dépannage ne reçoit aucun fait nouveau et garde les empreintes de référence.
- **DE-I7** Aucun lieu, vaisseau, organisation, nature ni valeur du monde n'est nommé dans le code.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| DE-T01 | 3.1 | Le monde de référence charge la société, son vaisseau, son service et les quatre réponses. | acceptation |
| DE-T02 | DE-I1 à I4 | Sur des pannes et des appels tirés au hasard, les invariants tiennent après chaque tick. | propriété |
| DE-T03 | 3.9 | Chaque refus est obtenu, l'état et le FactLog restant inchangés. | négatif |
| DE-T04 | DE-I5 | Rejeu complet et rejeu depuis un instantané pris en mission donnent les mêmes faits. | métamorphique |
| DE-T05 | 3.2 | Une règle qui émet un fait du composant est refusée. | négatif |
| DE-T06 | 3.8 | Un fait injecté qui détourne le dépanneur abandonne la mission, et un autre dépanneur sert l'appel. | exemple |
| DE-T07 | 3.4 | Un dépanneur dont le réservoir ne couvre pas la mission ne part pas, et aucun fait n'est écrit. | exemple |
| DE-T08 | 3.7 | Après suppression des anciens faits, les factures restent lisibles. | exemple |
| DE-T09 | DE-I6 | Les empreintes de référence existantes sont inchangées. | porte |
| DE-T10 | 3.1 | Le chargeur refuse un service sans statut, de valeur négative ou de référence inconnue, et une réponse hors des trois valeurs. | négatif |
| DE-T12 | 3.11 | Un ravitailleur vient, reste à couple, remplit le réservoir et reçoit le prix annoncé ; le rejeu donne le même état. | exemple |
| DE-T13 | 3.11 | Deux demandes au même tick, moteurs allumés, obtiennent deux ravitailleurs, coupent la propulsion et retiennent les vaisseaux jusqu'au plein. | exemple |
| DE-T11 | DE-I7 | La garde des identifiants de catalogue ne trouve dans le noyau aucun identifiant de donnée. | négatif |

## 7. Scénarios d'acceptation

`crates/kernel/tests/features/depannage.feature`.

| Id | Règle |
| --- | --- |
| DE-S1 | à sec, un vaisseau reçoit de quoi arriver, rentre à la base et son propriétaire est facturé |
| DE-S2 | après une autre panne, il est remorqué jusqu'à la base |
| DE-S3 | en vol, sa propulsion est coupée au départ du dépanneur |
| DE-S4 | les appels sont servis dans leur ordre par le dépanneur capable le plus proche ; sinon ils attendent |
| DE-S5 | ni un abordage, ni un vaisseau à quai, ni un dépanneur ne sont secourus |

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| service de dépannage | `rescue service` |
| dépanneur | `rescuer` |
| base (d'un dépanneur) | `base` |
| mission de dépannage | `rescue mission` |
| réponse (à une nature de détresse) | `response` |
| vaisseau secouru | `target` |

## 9. Sources

Aucune : DÉCISION DE CONCEPTION ; valeurs du monde de référence au statut CHOIX FICTIF.
