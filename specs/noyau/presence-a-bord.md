# Composant : présence d'un personnage à bord de son vaisseau

- Statut : validée par JF le 2026-12-04 (questions fermées : un personnage en chemin finit son trajet ; Q1 reportée à l’affectation selon le métier)
- Code : fait le 2026-12-04 ; précisions tirées du code en 3.1, 3.7 et section 5
- Modifiée par : `specs/noyau/routine-de-l-equipage.md` (2026-12-05, proposée : un équipier PNJ est, dès l'état zéro, dans la pièce de sa routine ; la pièce de départ de 3.2 et PA-T01 ne valent plus que pour un personnage contrôlé par un compte ; `room_of` d'un équipier en routine est déduit)
- Date : 2026-12-04
- Porte visée : G3 (étape « le monde vivant, vu par le joueur », reprise du radar de bord)
- Décisions servies : `docs/decisions/2026-12-04-presence-a-bord.md` (PB1 à PB4, proposée) ; `docs/decisions/2026-12-04-radar-de-bord.md` (RB1, proposée)
- Suppose : `specs/noyau/classes-et-prereglages.md` (plan du pont, section 3.4), `specs/noyau/avance-du-monde.md` (validée), `specs/noyau/serveur-sur-le-monde-de-depart.md` (validée)
- Source des règles : aucune ; statut DÉCISION DE CONCEPTION ; valeurs provisoires marquées dans les données

## 1. Objet

Savoir dans quelle pièce de son vaisseau se tient un personnage, et le laisser en changer. Le radar de bord ne sera vu que sur la passerelle (RB1) : il faut donc que le monde sache qui s'y trouve.

Exemple : le navigateur d'un Polo commence sur la passerelle. Il demande à aller dans la salle de propulsion ; il quitte la passerelle, marche 30 m par les portes, et y arrive au tick suivant. Pendant le trajet, il n'est dans aucune pièce.

Hors périmètre : l'affectation selon le métier (PB1, plus tard) ; les stations et la capitainerie ; sortir du vaisseau, monter à bord d'un autre ; portes verrouillées et droits délégués ; la commande du client (la marche locale de la vue `vessel`, IJ3, reste en place jusqu'à l'affichage du radar) ; ce qu'un personnage perçoit depuis une pièce (radar de bord).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| pièce de départ, trajet, vitesse, accès à la passerelle | `2026-12-04-presence-a-bord.md`, PB1 à PB4 |
| aucune donnée du monde dans le code ; paramètres corrigeables | `CLAUDE.md` ; consigne de JF du 2026-12-04 (section 2 de la décision) |
| état zéro sans fait de création | `docs/decisions/2026-12-03-etat-zero-du-monde.md` |
| actions par intention, conséquences par le seul noyau | `CLAUDE.md`, règles non négociables |
| noyau déterministe ; avance par sauts quelconques | `specs/noyau/avance-du-monde.md`, AV-I2 |

## 3. Comportement

### 3.1 Données

Trois tables du catalogue, une par valeur pour que chacune porte son statut (vue `specs/noyau/mcd/19-presence.mcd`) : `convention_de_presence.json` (genre de départ), `vitesse_de_marche.json`, `genre_reserve.json` (un genre par ligne). Le chargeur les réunit en un fait de définition `presence.convention.defined` v1 :

| Champ | Valeur | Statut |
| --- | --- | --- |
| `genre_de_depart` | `bridge` | DÉCISION DE CONCEPTION, `provisoire` ; `remplace_par` : affectation selon le métier |
| `vitesse_de_marche` | 1 400 mm/s | CHOIX FICTIF, `provisoire` ; `remplace_par` : vitesse selon la gravité, l'encombrement et l'état du personnage |
| `genres_reserves_a_l_equipage` | `["bridge"]` | DÉCISION DE CONCEPTION |

Aucun genre de pièce, aucune vitesse n'est écrit dans le code ni dans les tests : les tests lisent ces valeurs dans les données, ou les remplacent par des données de test (consigne de JF : paramètres corrigeables).

### 3.2 Pièce de départ (PB1)

À l'état zéro, chaque membre de l'équipage d'un vaisseau (fait `vessel.crew.member.assigned`, ou équipage créé par l'immatriculation v2) se tient dans la pièce du genre `genre_de_depart` du plan de sa classe. Aucun fait n'est écrit : l'absence de fait de présence vaut pièce de départ. Le plan valide d'une classe a exactement une pièce `bridge` (`classes-et-prereglages.md`, section 3.4) ; une donnée de départ qui nomme un genre absent du plan, ou présent plusieurs fois, est refusée au chargement (`world.presence_start_ambiguous`).

Un personnage à bord qui n'est pas de l'équipage (passager) n'a pas de pièce tant que **Q1** n'est pas tranchée ; il ne peut pas encore se déplacer.

### 3.3 Intention de déplacement (PB2)

Intention `character.room.move` v1, émise par le personnage que contrôle la session : `{ "room": "<id de pièce>" }`. Elle est acceptée si :

1. le personnage se tient dans une pièce d'un vaisseau (sinon `presence.not_in_room`, qui couvre aussi le personnage en chemin) ;
2. la pièce existe dans le plan de la classe et n'est pas celle où il se tient (`presence.room_unknown`, `presence.same_room`) ;
3. un chemin la relie par les portes du plan (`presence.room_unreachable`) ;
4. ni la pièce visée ni aucune pièce traversée n'est d'un genre réservé, sauf si le personnage est membre de l'équipage du vaisseau (`presence.crew_only`, PB4).

Le chemin retenu est le plus court ; à longueur égale, le premier dans l'ordre des identifiants de pièce. Seules les pièces réservées empêchent un chemin pour un non-membre : un chemin plus long qui les évite est retenu.

### 3.4 Durée du trajet

La longueur du chemin est la somme, en millimètres, des distances de Manhattan entre centres successifs : centre de la pièce de départ, centre de chaque porte franchie, centre de chaque pièce traversée, centre de la pièce visée. Le plan est en mètres entiers ; les centres sont en millimètres, donc entiers.

Durée = longueur ÷ `vitesse_de_marche`, en millisecondes du monde, arrondie au supérieur. Tick d'arrivée = tick de l'intention + durée ÷ durée du tick de région, arrondi au supérieur, et au moins 1. Exemple : 30 m à 1,4 m/s, soit 21 429 ms, arrivée au tick suivant ; 300 m, 214 286 ms, quatre ticks plus tard.

### 3.5 Faits

| Fait | Champs | Émetteur |
| --- | --- | --- |
| `character.walk.started` v1 | `character`, `vessel`, `from`, `to`, `arrival_tick` | le noyau, sur intention acceptée |
| `character.room.reached` v1 | `character`, `vessel`, `room` | le noyau, à l'échéance `arrival_tick` |

Entre les deux faits, le personnage est **en chemin** : il n'est dans aucune pièce. Les deux types déclarent leurs émetteurs et kinds dans leur schéma.

### 3.6 Lecture

`Kernel::room_of(character)` rend `InRoom { vessel, room }`, `Walking { vessel, to, arrival_tick }` ou `NotAboard`. C'est la vérité du moteur, réservée au noyau et aux règles (le radar de bord la lira) ; rien n'est envoyé au client par ce composant.

### 3.7 Serveur

Le serveur accepte `character.room.move` v1 (`schemas/intents/character.room.move.v1.schema.json`) en plus de `logbook.entry.add` v1, avec le même contrôle de la session (personnage contrôlé, identifiant d'intention valide). Une charge mal formée reçoit le refus de protocole `protocol.malformed` ; un refus du noyau est rendu avec son code stable, sans texte (A12). Le tick 0 est scellé par le point de contrôle de l'état zéro : un déplacement s'y écrit au plus tôt au tick 1.

## 4. Invariants

- **PA-I1.** À tout tick, un membre d'équipage est soit dans exactement une pièce de son vaisseau, soit en chemin.
- **PA-I2.** Un personnage qui n'est pas de l'équipage n'est jamais dans une pièce d'un genre réservé, ni en chemin à travers elle.
- **PA-I3.** L'arrivée a lieu exactement au tick `arrival_tick`, quels que soient les sauts de l'avance.
- **PA-I4.** Rejouer le FactLog depuis l'état zéro rend les mêmes pièces.
- **PA-I5.** Genre de départ, vitesse et genres réservés ne viennent que des données.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| PA-T01 | 3.2, PA-I1 | Sur le monde de départ chargé, chaque membre d'équipage de chaque vaisseau est dans la pièce du genre de départ, et le FactLog ne contient aucun fait de présence. | propriété |
| PA-T02 | 3.3, 3.4 | Dans un vaisseau de test dont le plan est fourni par le test, un membre d'équipage demande une pièce à deux portes de lui : `character.walk.started` porte le tick d'arrivée calculé depuis la longueur et la vitesse des données, puis `character.room.reached` est écrit à ce tick. | exemple |
| PA-T03 | 3.5, PA-I1 | Entre les deux faits, `room_of` rend `Walking` ; une nouvelle intention de déplacement est refusée avec `presence.not_in_room`. | négatif |
| PA-T04 | PA-I2 | Un personnage non membre ne peut ni viser ni traverser une pièce réservée (`presence.crew_only`) ; s'il existe un chemin plus long qui l'évite, il est retenu. Tant que Q1 n'est pas tranchée, un non-membre n'a pas de pièce : le test porte sur le calcul du chemin. | négatif |
| PA-T05 | 3.3 | Une pièce inconnue, la pièce courante et une pièce sans chemin sont refusées avec leur code. | négatif |
| PA-T06 | PA-I3 | Avancer jusqu'après l'arrivée d'un seul saut, tick par tick ou par sauts tirés au hasard à compteur sur 5 racines donne le même FactLog. | métamorphique |
| PA-T07 | PA-I5 | Avec une vitesse et un genre de départ changés dans les données de test, le tick d'arrivée et la pièce de départ changent en conséquence ; les sources du composant de présence (`crates/kernel/src/presence.rs`) ne contiennent aucun genre de pièce littéral (la vue du vaisseau, plus ancienne, en contient : hors de ce composant). | propriété |
| PA-T08 | PA-I4 | Un noyau reconstruit depuis l'état zéro et le FactLog rend les mêmes pièces que celui qui a vécu les trajets. | métamorphique |
| PA-T09 | 3.7 | Le serveur transmet au noyau `character.room.move` v1 pour le personnage de la session, refuse une charge mal formée avec `malformed`, et rend le code d'un refus du noyau. | exemple |
| PA-T10 | 3.2 | Une donnée de départ dont le genre est absent du plan d'une classe, ou y figure deux fois, est refusée au chargement avec `world.presence_start_ambiguous`. | négatif |

## 6. Cas limites

- Équipage d'un vaisseau détruit ou d'un personnage mort : hors périmètre tant que ces faits n'existent pas.
- Deux intentions au même tick pour le même personnage : la seconde trouve le personnage en chemin et est refusée (PA-T03).
- Trajet plus long que la durée de vie du serveur : rien n'est à sauvegarder hors du FactLog (`avance-du-monde.md`, 3.5).

## 7. Questions ouvertes

- **Q1** (règle de jeu, reportée par JF le 2026-12-04 à l’affectation selon le métier) : où se tient, à l'état zéro, un personnage à bord qui n'est pas de l'équipage ? Ne bloque pas le radar : aucun passager n'existe aujourd'hui dans le monde de départ à vérifier au codage.

## 8. Sources

Composant sans source de règle : valeurs statuées dans les données (3.1).
