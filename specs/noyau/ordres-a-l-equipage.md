# Composant : ordres du commandant à un équipier, et retour à la routine

- Statut : validée par JF le 2026-12-05 (questions fermées : quatre ordres et leurs durées ; métiers qui commandent, même pièce, ordre qui remplace le précédent, ordre au veilleur permis)
- Date : 2026-12-05
- Code : fait le 2026-12-05 (OQ-T01 à OQ-T10 ; `crates/kernel/src/crew_order.rs`, `crates/kernel/tests/crew_order.rs`, `crates/server/tests/presence.rs`)
- Porte visée : G3 (étape « le monde vivant, vu par le joueur »)
- Décisions servies : `docs/decisions/2026-12-05-vie-de-l-equipage.md` (VE5, proposée) ; `docs/decisions/2026-11-20-delegation-ordres.md` (A11, acceptée : l'exécutant distinct de l'ordonnateur)
- Suppose : `specs/noyau/routine-de-l-equipage.md`, `specs/noyau/presence-a-bord.md` (trajets et faits de présence)
- Source des règles : aucune ; DÉCISION DE CONCEPTION ; durées CHOIX FICTIF provisoire, dans les données

## 1. Objet

Le commandant s'approche d'un équipier, dans la même pièce, et lui donne un ordre. L'équipier l'exécute, rend compte, puis reprend sa routine là où elle en est.

Exemple : à 10 h 00, le commandant d'un Polo est au carré avec la soignante, qui y mange. Il lui ordonne d'aller travailler à la soute. Elle marche jusqu'à la soute et y travaille jusqu'à 12 h 00. Elle rend compte, puis, sa routine la plaçant à l'infirmerie, elle s'y rend.

Hors périmètre :
- un ordre structuré à étapes conditionnelles (A11 complet) ;
- un ordre donné à distance ;
- le refus d'obéir, le gradient d'autorité, la fatigue ;
- l'effet du travail sur les systèmes, qui attend la brique électricité.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| quatre ordres, durées, sommeil, même pièce | VE5 |
| exécutant distinct de l'ordonnateur ; compte rendu | A11 |
| conséquences par le seul noyau ; actions par intention | `CLAUDE.md`, règles non négociables |
| paramètres corrigeables | consigne de JF du 2026-12-04 |

## 3. Comportement

### 3.1 Données

`convention_d_ordre.json`, réunie avec la routine dans `crew.routine.defined` v1 :

| Champ | Valeur | Statut |
| --- | --- | --- |
| `duree_travail_ordonne` | 120 min | CHOIX FICTIF, provisoire |
| `duree_pause` | 30 min | CHOIX FICTIF, provisoire |
| `genre_de_pause` | `mess` | CHOIX FICTIF, provisoire |
| `metiers_qui_commandent` | `["commandant"]` | DÉCISION DE CONCEPTION, `provisoire` ; `remplace_par` : autorité selon les statuts de l'organisation |
| `activites_sans_ordre` | `["sleep"]` | DÉCISION DE CONCEPTION |

### 3.2 Intention `crew.order.give` v1

Émise par le personnage que contrôle la session : `{ "member": <numéro d'équipier>, "kind": "work" | "watch" | "pause" | "follow" | "release", "room": "<id de pièce>" }`. `room` n'est donné que pour `work`.

Le **numéro d'équipier** est le rang du membre dans l'équipage du vaisseau trié par identifiant d'entité, à partir de 1. Le message `aboard` le donne pour chaque équipier ; ce n'est pas un identifiant d'entité (BV-I4).

### 3.3 Acceptation

Le noyau accepte l'ordre si toutes ces conditions sont remplies, sinon il le refuse avec le code indiqué :

1. L'ordonnateur est membre de l'équipage du vaisseau, et son métier figure dans `metiers_qui_commandent` (`crew.not_in_command`).
2. Le numéro désigne un autre membre, et ce membre est un PNJ (`crew.unknown_member`).
3. Les deux se tiennent dans la même pièce ; ni l'un ni l'autre n'est en chemin (`crew.out_of_earshot`).
4. L'activité courante du membre n'est pas dans `activites_sans_ordre` (`crew.asleep`).
5. Pour `work` : la pièce existe et un chemin y mène (`presence.room_unknown`, `presence.room_unreachable`). Pour `watch` : une veille est en cours selon la routine, et le membre n'en est pas le veilleur (`crew.no_watch`, `crew.already_on_watch`). Pour `release` : le membre suit l'ordonnateur (`crew.not_following`).

Un nouvel ordre accepté remplace celui en cours : `crew.order.ended` est écrit avec le motif `superseded`.

### 3.4 Exécution

| Ordre | Pièce | Fin |
| --- | --- | --- |
| `work` | `room` | `duree_travail_ordonne` après l'arrivée |
| `pause` | la pièce du `genre_de_pause` | `duree_pause` après l'arrivée |
| `watch` | la passerelle | à la fin de la veille en cours selon la routine |
| `follow` | celle de l'ordonnateur | sur `release` |

L'équipier part au tick de l'ordre, par un trajet de la présence à bord (`character.walk.started`, puis `character.room.reached`).

Pour `follow`, chaque fois que l'ordonnateur atteint une pièce, le suiveur part vers elle au même tick. Quand l'ordonnateur quitte le vaisseau, l'ordre prend fin avec le motif `left`.

Pour `watch`, le veilleur relevé est lui aussi hors routine jusqu'à la fin de la veille. Il va au carré, la pièce du segment « reste » de la journée type.

### 3.5 Faits

| Fait | Champs | Émetteur |
| --- | --- | --- |
| `crew.order.accepted` v1 | `vessel`, `member`, `ordered_by`, `kind`, `room` (facultatif), `until_tick` (facultatif) | le noyau, sur intention acceptée |
| `crew.watch.handed_over` v1 | `vessel`, `from`, `to`, `until_tick` | le noyau, avec un ordre `watch` |
| `crew.order.ended` v1 | `vessel`, `member`, `kind`, `reason` : `done`, `released`, `superseded` ou `left` | le noyau, à l'échéance ou sur l'événement |

`until_tick` est connu dès l'acceptation pour `watch`. Pour `work` et `pause`, il est fixé à l'arrivée et porté par `crew.order.ended` à l'échéance. Le fait de fin vaut compte rendu (`paroles-de-l-equipage.md`).

### 3.6 Retour à la routine

Après `crew.order.ended` (et à la fin d'une relève pour le veilleur relevé), l'équipier part vers la pièce que lui donne sa routine à ce tick. Il émet un trajet ordinaire. À l'arrivée, si cette pièce est encore celle de sa routine, il est de nouveau **en routine** : sa présence redevient déduite, sans autre fait. Sinon, il repart aussitôt vers la nouvelle pièce.

L'état d'un équipier (en routine, sous un ordre, en retour) se reconstruit au rejeu depuis ces faits ; il n'est pas stocké ailleurs.

### 3.7 Lecture et serveur

- `Kernel::crew_state(character)` rend `Routine`, `Order { kind, room, until_tick }` ou `Rejoining { to }`.
- `Kernel::watchkeeper` (routine, 3.6) tient compte des relèves.
- Le serveur accepte `crew.order.give` v1 (schéma à créer dans `schemas/intents/`), avec le même contrôle de session que `character.room.move`. Un refus est rendu par son code stable, sans texte (A12).

## 4. Invariants

- **OQ-I1.** À tout tick, un équipier est soit en routine, soit sous un seul ordre, soit en retour.
- **OQ-I2.** Tout ordre accepté prend fin par exactement un `crew.order.ended`.
- **OQ-I3.** Un équipier dont l'activité de routine est le sommeil ne reçoit aucun ordre.
- **OQ-I4.** Rejouer le FactLog depuis l'état zéro rend les mêmes états et les mêmes pièces.
- **OQ-I5.** Durées, genre de pause et métiers qui commandent ne viennent que des données.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| OQ-T01 | 3.3, 3.4 | Le commandant de test ordonne `work` vers une pièce à un équipier de sa pièce : l'équipier y marche, y reste la durée des données, puis `crew.order.ended` (`done`) est écrit. | exemple |
| OQ-T02 | 3.6 | Après la fin d'un ordre, l'équipier marche vers la pièce de sa routine et y redevient en routine ; si la routine a changé de pièce pendant le trajet, il repart. | exemple |
| OQ-T03 | 3.4 | `watch` donné à un équipier hors de veille : il tient la passerelle, `watchkeeper` le rend, le veilleur relevé va au carré, et les deux reprennent leur routine à la fin de la veille. | exemple |
| OQ-T04 | 3.4 | `follow` : le suiveur rejoint chaque pièce atteinte par le commandant ; `release` termine l'ordre avec `released`. | exemple |
| OQ-T05 | 3.3, OQ-I3 | Un ordre à un équipier endormi, dans une autre pièce, ou en chemin est refusé avec son code. | négatif |
| OQ-T06 | 3.3 | Un ordonnateur dont le métier n'est pas dans les données reçoit `crew.not_in_command` ; un numéro hors équipage, `crew.unknown_member`. | négatif |
| OQ-T07 | 3.3, OQ-I2 | Un second ordre remplace le premier : `crew.order.ended` (`superseded`) précède le nouvel `crew.order.accepted`. | exemple |
| OQ-T08 | OQ-I4 | Un noyau reconstruit depuis l'état zéro et le FactLog rend les mêmes `crew_state` et `room_of` que celui qui a vécu les ordres, après des sauts quelconques. | métamorphique |
| OQ-T09 | OQ-I5 | Avec des durées et un genre de pause changés dans les données de test, les fins et les pièces changent ; `crates/kernel/src/crew_order.rs` ne contient aucun métier, genre ni durée littéral. | propriété |
| OQ-T10 | 3.7 | Le serveur transmet `crew.order.give` v1 pour le personnage de la session, refuse une charge mal formée avec `protocol.malformed`, et rend le code d'un refus du noyau. | exemple |

## 6. Cas limites

- Un équipier sous un ordre `follow` dont le commandant se déconnecte : le personnage reste dans le monde, l'ordre continue.
- Un ordre `watch` alors que la veille finit au tick suivant : il est accepté, et prend fin à ce tick.
- Un ordre au veilleur lui-même : `work` ou `pause` laisse la passerelle vide jusqu'à la fin de sa veille. C'est voulu : le commandant en décide.

## 7. Choix techniques (tranchés par Claude, signalés)

- Numéro d'équipier plutôt qu'un nom : deux équipiers peuvent porter le même prénom.
- Pas de fait de compte rendu distinct : `crew.order.ended` le porte (un fait à un seul endroit).

## 8. Questions ouvertes

Aucune.

## 9. Sources

Composant sans source de règle : valeurs statuées dans les données (3.1).
