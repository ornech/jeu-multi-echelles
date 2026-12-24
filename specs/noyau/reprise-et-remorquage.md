# Composant du noyau : reprise de vol, transfert de carburant et remorquage

- Statut : validée par Claude sur délégation de JF du 2026-11-29, accord compris pour les scénarios de la section 7
- Date : 2026-11-29
- Code : fait le 2026-11-29 (RT-T01 à T07, scénarios de la section 7 réussis)
- Porte visée : aucune en propre ; troisième module du secours, avant les comptes des propriétaires et le service de dépannage
- Met en œuvre `docs/decisions/2026-11-29-deroulement-du-secours.md` (acceptée : transfert puis départ du vaisseau secouru, remorquage, instantanés)
- Complète `specs/noyau/rendez-vous.md` ; remplace ses simplifications `no_restart_adrift` et `endless_alongside`
- Suppose : `specs/noyau/vol-et-carburant.md`, `specs/noyau/trajectoire-a-bascule-libre.md`
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION

## 1. Objet

Permettre à un vaisseau à la dérive ou à couple de **reprendre son vol** vers une station, à un vaisseau à couple de lui **transférer du carburant**, et de le **remorquer**.

Exemple : l'Aube est à sec entre Deimos et Phobos. Un autre vaisseau la rejoint, lui transfère 8 000 kg, et l'Aube repart vers Deimos. Si elle avait eu une fuite, il l'aurait remorquée.

Le composant ne décide rien : qui secourt qui, combien et quand relève du service de dépannage.

Hors périmètre : service de dépannage, comptes, prix et dettes ; réparation ; remorquer plusieurs vaisseaux ; reprendre un vol vers un vaisseau ; manœuvres d'attelage, collisions ; qui a le droit de transférer ou de remorquer ; carte, journal de bord et client.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| noyau déterministe, sans flottant | `CLAUDE.md` ; `specs/noyau/outillage-du-depot.md` |
| le canal transporte des faits ; le moteur calcule les conséquences | `CLAUDE.md` |
| conservation du carburant | `specs/noyau/vol-et-carburant.md`, FL-I1 |

## 3. Comportement

### 3.1 Faits

Genre `world`, émetteur : moteur du monde, version 1, champs entiers, tous injectés par une source.

| Type | Champs |
| --- | --- |
| `vessel.resumption.programmed` | vaisseau, station de destination, accélération (mm/s²) |
| `vessel.fuel.transferred` | vaisseau donneur, vaisseau receveur, quantité (kg) |
| `vessel.tow.programmed` | vaisseau remorqueur, vaisseau remorqué, station de destination, accélération (mm/s²) |

Un monde qui définit les types de faits du vol définit ceux-ci. Aucune règle n'émet ces faits. Aucun fait nouveau n'est écrit par le moteur.

### 3.2 États

S'ajoute à `specs/noyau/rendez-vous.md`, section 3.2 :

| État | Entrée | Sortie |
| --- | --- | --- |
| à la dérive | panne sèche, coupure, ou départ de la cible qu'il accompagnait | reprise de vol ; remorquage |
| à couple (cible) | fin du rendez-vous | reprise de vol ; remorquage (comme remorqueur) ; départ de la cible |
| en vol (remorqueur) | remorquage | arrivée, panne sèche ou coupure |
| remorqué (remorqueur) | remorquage | arrivée, panne sèche ou coupure du remorqueur |

Tout départ d'un vaisseau — reprise ou remorquage, comme remorqueur ou remorqué — fait passer **à la dérive** les autres vaisseaux à couple de lui : ils gardent la position et la vitesse communes.

### 3.3 Reprise de vol

Conditions : le vaisseau est **à la dérive** ou **à couple** ; réservoir **non vide** ; destination rattachée au même corps central que la dérive ; accélération bornée comme pour un vol ; **aucun vaisseau en route vers lui**.

La trajectoire part de sa position et de sa vitesse à l'heure du fait et vise la station comme un vol (`specs/noyau/trajectoire-a-bascule-libre.md`). La destination devient la destination programmée. Consommation, arrivée, amarrage, panne sèche, appel de détresse et coupure sont ceux d'un vol.

### 3.4 Transfert de carburant

Conditions : l'un des deux vaisseaux est **à couple de l'autre**, dans un sens ou dans l'autre (étendu le 2026-12-24, `docs/decisions/2026-12-24-equipage-de-joueurs.md`) ; quantité d'au moins 1 kg, au plus le contenu du donneur et la place restante du receveur. La quantité passe d'un réservoir à l'autre à l'instant du fait : le grand livre transfère, rien ne se crée ni ne se détruit. Un receveur resté à la dérive ne repart pas de lui-même.

### 3.5 Remorquage

Conditions : le remorqueur est **à couple du remorqué** ; réservoir du remorqueur **non vide** ; destination comme pour une reprise ; **aucun vaisseau en route vers le remorqué** ; accélération au plus égale à la limite de vol et à la poussée du remorqueur divisée par la **masse des deux vaisseaux**, chargement et carburant compris.

Le vol est celui du remorqueur, avec la masse des deux : seul son réservoir brûle, à sa vitesse d'éjection. La destination devient la destination programmée du remorqueur ; celle du remorqué est effacée. La position du remorqué est celle du remorqueur.

À l'arrivée, le moteur écrit l'arrivée et l'amarrage du remorqueur comme pour un vol, et l'amarrage du remorqué au même tick. Une panne sèche ou une coupure du remorqueur laisse les deux à la dérive, à la même position et à la même vitesse ; l'appel de détresse d'une panne sèche est celui du remorqueur.

Un vaisseau remorqué ne programme ni destination ni départ, ne reçoit ni plein ni transfert et n'accepte ni coupure ni rendez-vous.

### 3.6 Requêtes

L'état rend en plus « remorqué », avec le remorqueur. Un vol repris ou un remorquage rend pour origine la station de départ du vol qui a mené à la dérive. La progression est celle du remorqueur. Position, carburant et destination programmée valent pour tous les états.

### 3.7 Refus

Un fait refusé ne change ni l'état ni le FactLog. S'ajoutent à ceux du vol et du rendez-vous, qui s'appliquent (`flight_unknown_vessel` vaut pour les deux vaisseaux) :

| Code | Fait | Cas |
| --- | --- | --- |
| `flight_not_adrift` | reprise | vaisseau ni à la dérive ni à couple |
| `flight_not_alongside` | transfert, remorquage | le vaisseau n'est pas à couple de l'autre |
| `flight_awaited` | reprise, remorquage | un vaisseau est en route vers lui |
| `flight_bad_quantity` | transfert | quantité hors des bornes de la section 3.4 |
| `flight_empty_tank` | reprise, remorquage | réservoir vide |

### 3.8 Précision et valeurs de contrôle

Écarts de `specs/noyau/vol-et-carburant.md`, section 3.10. Calculées le 2026-11-29 hors du noyau ; vaisseaux de 60 000 kg sans carburant, accélération de 9 810 mm/s² sauf mention. « Coupure » : celle de `specs/noyau/rendez-vous.md`, section 3.7 (dérive depuis 600 000 ms, 23 507 kg à bord).

| Étape | Résultat |
| --- | --- |
| coupure, reprise vers Deimos au tick 20 | durée 2 269 781 ms ; arrivée au tick 58 ; 1 839 kg brûlés |
| remorquage au tick 60 vers Deimos à 7 000 mm/s², remorqueur à 22 145 kg, remorqué à 23 507 kg | masse 165 652 kg, au plus 7 343 mm/s² ; arrivée au tick 132 ; 4 882 kg brûlés |
| même remorquage, au tick 70 | position (−4 122 100 ; 1 615 992) m |
| panne sèche à 1 000 kg ; rendez-vous au tick 30, 24 000 kg à bord | fin au tick 116 ; 4 127 kg brûlés, 19 873 kg restent |
| transfert de 8 000 kg, puis reprises vers Deimos au tick 118 | arrivées au tick 259 ; le receveur brûle 5 403 kg, le donneur 5 711 kg |

## 4. Simplifications

| Identifiant | Simplification (provisoire) | Remplacée par |
| --- | --- | --- |
| `instant_transfer` | transfert sans durée ni débit | équipements de transfert |
| `instant_hitch` | attelage sans durée ni manœuvre | manœuvres d'approche |
| `rigid_tow` | le remorqueur pousse les deux masses sans limite propre à l'attelage | contraintes de structure |
| `lone_alongside` | un vaisseau laissé par sa cible dérive avec la même vitesse, sans collision | manœuvres et collisions |

S'ajoutent celles du vol, du trajet et du rendez-vous.

## 5. Invariants

- **RT-I1** Le bilan du carburant tient à travers transferts, reprises et remorquages ; un transfert ne change pas la somme des réservoirs.
- **RT-I2** Un vaisseau immatriculé est dans un seul état ; un vaisseau à couple a une cible à la dérive ; un remorqué a un remorqueur en vol.
- **RT-I3** Un remorqué a la position de son remorqueur et ne brûle rien.
- **RT-I4** Mêmes faits, mêmes états, au rejeu complet comme depuis un instantané.
- **RT-I5** Un monde sans ces faits garde les mêmes états et les empreintes de référence.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| RT-T01 | 3.8 | Les valeurs de contrôle sont retrouvées aux écarts près. | exemple |
| RT-T02 | RT-I1 à I3 | Sur des suites tirées au hasard de vols, coupures, rendez-vous, transferts, reprises et remorquages, les invariants tiennent après chaque fait. | propriété |
| RT-T03 | 3.7 | Chaque refus est obtenu, l'état et le FactLog restant inchangés. | négatif |
| RT-T04 | 3.5 | Une panne sèche ou une coupure du remorqueur laisse les deux vaisseaux à la dérive ensemble. | exemple |
| RT-T05 | RT-I4 | Rejeu complet et rejeu depuis un instantané pris en remorquage donnent les mêmes faits. | métamorphique |
| RT-T06 | 3.1 | Une règle qui émet un de ces faits est refusée. | négatif |
| RT-T07 | RT-I5 | Les empreintes de référence existantes sont inchangées. | porte |

## 7. Scénarios d'acceptation

`crates/kernel/tests/features/reprise_et_remorquage.feature`.

| Id | Règle |
| --- | --- |
| RT-S1 | un vaisseau à la dérive qui a du carburant reprend son vol |
| RT-S2 | un vaisseau à couple transfère du carburant, et chacun repart |
| RT-S3 | un vaisseau à couple remorque sa cible jusqu'à une station |

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| reprise de vol | `resumption` |
| transfert de carburant | `fuel transfer` |
| remorquage | `tow` |
| remorqueur | `tug` |
| remorqué | `towed` |

## 9. Sources

Aucune : DÉCISION DE CONCEPTION.
