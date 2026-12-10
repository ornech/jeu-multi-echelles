# Composant : routine de l'équipage (veille tournante, journée type, lieu de travail)

- Statut : validée par JF le 2026-12-05 (questions fermées du 2026-12-04 et du 2026-12-05 : routine déduite, veille 24 h ÷ veilleurs plafonnée à 7 h, table des métiers, relève attendue au plus 1 h avec un fait pour le moral) ; modifiée le 2026-12-05 sur réponse de JF : une cabine par membre (3.4, RU-T13)
- Date : 2026-12-05
- Code : fait le 2026-12-05 (RU-T01 à RU-T11 et RU-T13 à RU-T16 : `crates/kernel/src/routine.rs`, `crates/kernel/tests/routine.rs`, chargeur `crates/world/src/routine.rs` ; RU-T12, relève en retard : `crates/kernel/tests/crew_order.rs`)
- Porte visée : G3 (étape « le monde vivant, vu par le joueur »)
- Décisions servies : `docs/decisions/2026-12-05-vie-de-l-equipage.md` (VE1 à VE4, proposée)
- Modifie : `specs/noyau/presence-a-bord.md` (3.2 et PA-T01 : la pièce de départ ne vaut plus que pour un personnage contrôlé ; 3.6 : `room_of` d'un équipier en routine est déduit)
- Suppose : `specs/noyau/presence-a-bord.md` (chemin et accès, 3.3 ; effet immédiat, 3.4, selon `docs/decisions/2026-12-05-tache-au-serveur.md`), `specs/noyau/avance-du-monde.md` (validée), `specs/noyau/classes-et-prereglages.md` (plan du pont)
- Source des règles : aucune ; CHOIX FICTIF provisoire (réponse de JF du 2026-12-04) ; valeurs marquées dans les données

## 1. Objet

Faire vivre l'équipage de chaque vaisseau sans joueur : chacun veille à son tour à la passerelle, travaille dans sa zone, mange, se détend et dort, chaque jour, et marche d'une pièce à l'autre.

Exemple : un Polo sans joueur a six PNJ, donc six veilles de 4 h. Le mécanicien, deuxième veilleur, tient la passerelle de 04 h 00 à 08 h 00, heure de bord. À 08 h 00, il marche jusqu'au carré, mange jusqu'à 08 h 30, puis va à la salle de propulsion jusqu'à 16 h 30. Il remange, passe le temps libre au carré jusqu'à 20 h 00 et dort à sa couchette jusqu'à 04 h 00. Aucun fait n'est écrit pour tout cela.

Hors périmètre :
- les ordres et le retour à la routine (`ordres-a-l-equipage.md`) ;
- les paroles (`paroles-de-l-equipage.md`) ;
- l'animation dans le client (`marche-de-l-equipage.md`) ;
- la fatigue appliquée aux horaires ;
- les PNJ hors des vaisseaux ;
- les passagers (Q1 de `presence-a-bord.md`).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| routine déduite, sans fait | VE1 |
| veille tournante, durée 24 h ÷ veilleurs, plafond 7 h | VE2 |
| journée type | VE3 |
| lieu de travail selon le métier, repli sur la passerelle | VE4 |
| qui est de quart est connu à tout instant | `docs/decisions/2026-11-20-facteurs-humains.md`, section 3 |
| aucune donnée du monde dans le code ; paramètres corrigeables | `CLAUDE.md` ; consigne de JF du 2026-12-04 |
| noyau déterministe ; avance par sauts quelconques | `specs/noyau/avance-du-monde.md`, AV-I2 |

## 3. Comportement

### 3.1 Données

Trois tables du catalogue, réunies par le chargeur en un fait de définition `crew.routine.defined` v1 :

**`journee_type.json`** : segments dans l'ordre, à partir du début de la veille du personnage.

| Ordre | Activité | Durée | Lieu | Statut |
| --- | --- | --- | --- | --- |
| 1 | `watch` | durée de veille (3.3) | genre `bridge` | CHOIX FICTIF, provisoire |
| 2 | `meal` | 30 min | genre `mess` | CHOIX FICTIF, provisoire |
| 3 | `work` | 480 min | lieu de travail (3.4) | CHOIX FICTIF, provisoire |
| 4 | `meal` | 30 min | genre `mess` | CHOIX FICTIF, provisoire |
| 5 | `leisure` | le reste | genre `common` | CHOIX FICTIF, provisoire |
| 6 | `sleep` | 480 min | genre `quarters` | CHOIX FICTIF, provisoire |

`remplace_par` : horaires selon la fatigue, l'organisation et les ordres permanents du second. Exactement un segment de durée « reste » et un segment `watch` ; sinon, refus au chargement (`world.routine_invalid`).

**`lieu_de_travail.json`** : une ligne par métier, une ou plusieurs pièces (identifiants du plan), statut CHOIX FICTIF, provisoire, `remplace_par` : poste attribué par l'organisation.

| Métier | Pièces |
| --- | --- |
| `commandant`, `navigateur`, `navigateur_communicant`, `equipier_polyvalent`, `membre_equipage`, `responsable` | `bridge` |
| `mecanicien`, `mecanicien_propulsion` | `propulsion` |
| `technicien`, `technicien_maintenance` | `power` |
| `technicien_energie_support_vie` | `power`, `life_support` |
| `responsable_cargaison`, `logisticien` | `cargo` |
| `soignant` | `medical` |
| `agent_securite` | `security` |

**`convention_de_routine.json`** :

| Champ | Valeur | Statut |
| --- | --- | --- |
| `plafond_de_veille` | 420 min | CHOIX FICTIF, provisoire |
| `genre_de_repli` | `bridge` | DÉCISION DE CONCEPTION |
| `attente_maximale_de_releve` | 60 min | CHOIX FICTIF, provisoire (réponse de JF du 2026-12-05) |
| `heure_de_bord` | temps du monde, 00 h 00 au tick 0 | DÉCISION DE CONCEPTION, `provisoire` ; `remplace_par` : heure de bord propre à chaque vaisseau |

**`pause.json`** (sortes de pause hors de la pièce, 3.7) : une ligne par sorte, `activite`, `genre`, `duree`.

| Sorte | Activité | Genre | Durée | Statut |
| --- | --- | --- | --- | --- |
| `boire` | `drink` | `mess` | 10 min | CHOIX FICTIF, provisoire |

`remplace_par` : pauses selon la faim, la soif, la fatigue et les besoins (`specs/regles/etat-des-equipiers.md`). **`activite_avec_pause.json`** : les activités interrompues par une pause (`work`, `leisure`) ; **`convention_de_routine.json`** porte `pause_toutes_les` (120 min, CHOIX FICTIF, provisoire).

Aucun métier, genre, activité ni durée n'est écrit dans le code ni dans les tests : ils lisent les données ou des données de test (consigne de JF).

### 3.2 Qui suit une routine

Un membre de l'équipage d'un vaisseau (état zéro ou `vessel.crew.member.assigned`) suit la routine s'il n'est pas contrôlé par un compte. Le personnage d'un joueur n'en a pas : sa présence reste celle de `presence-a-bord.md`, avec la pièce de départ de 3.2 de cette spécification. Un équipier sous un ordre (`ordres-a-l-equipage.md`) est **hors routine** jusqu'à son retour.

### 3.3 Veille tournante

- **Veilleurs** : les équipiers qui suivent la routine, triés par identifiant d'entité ; N est leur nombre.
- **Durée de veille** : W = min(1 440 min ÷ N, `plafond_de_veille`), arrondie au tick inférieur.
- **Début de la veille** du veilleur de rang i (à partir de 0) : à i × W après 00 h 00, heure de bord, chaque jour.
- Si N × W < 24 h, la passerelle est sans veilleur de N × W à 24 h. C'est voulu : un équipage réduit ne couvre pas tout.

N change seulement quand l'équipage change. Comme ce changement est un fait, la rotation se recalcule depuis ce tick. Un équipier sous un ordre reste compté parmi les veilleurs : sa veille est alors vacante, sauf relève (`ordres-a-l-equipage.md`).

Exemples : N = 6, W = 240 min ; N = 5, W = 288 min ; N = 2, W = 420 min, passerelle vide 10 h par jour.

### 3.4 Journée et pièce

À partir du début de sa veille, chaque veilleur enchaîne les segments de `journee_type`. Le segment « reste » dure 1 440 min moins la somme des autres, et au moins 0 min.

Lieu d'un segment :
- genre : la pièce de ce genre dans le plan de la classe. Si le plan en a plusieurs, chaque membre a la sienne (réponse de JF du 2026-12-05) : le membre de rang k de l'équipage (trié par identifiant d'entité, à partir de 0, membres contrôlés par un compte compris) prend la pièce de rang k modulo leur nombre, pièces triées par identifiant. Au-delà du nombre de pièces, des membres partagent la même pièce, à des heures que leurs veilles décalent (couchette chaude) ;
- travail : les pièces du métier. S'il y en a plusieurs, le segment est partagé en parts égales, dans l'ordre de la table (arrondies au tick, le reste revient à la dernière part).

Une pièce absente du plan, un genre absent, un métier absent de la table : le lieu est la pièce du `genre_de_repli`. Un avertissement est écrit au chargement pour chaque classe et métier concernés ; il n'y a pas de refus, pour que le monde de départ charge toujours.

Exemple de cabines : un Polo a six cabines `cabin_1` à `cabin_6` ; le premier membre de l'équipage dort dans `cabin_1`, le sixième dans `cabin_6`. Un septième membre partagerait `cabin_1` avec le premier.

### 3.5 Marche

Quand la pièce change d'un segment au suivant, l'équipier est dans la nouvelle pièce dès le premier tick du nouveau segment (TS1, sans fait) ; le client anime sa marche. À l'état zéro, chaque équipier est dans la pièce du segment qui couvre le tick 0, sans marche.

**Relève.** Le veilleur entrant en routine est sur la passerelle au premier tick de sa veille. Le veilleur sortant ne quitte la passerelle qu'au tick où l'entrant y est ; c'est à ce tick que la veille change de main.

**Relève en retard** (réponse de JF du 2026-12-05). Si l'entrant n'est pas là au début de sa veille (sous un ordre, ou en retour à sa routine), le sortant l'attend, au plus `attente_maximale_de_releve`. Si l'entrant arrive dans ce délai, la veille change de main à son arrivée ; sinon, le sortant part et la passerelle reste sans veilleur jusqu'à l'arrivée de l'entrant. Dans les deux cas, le noyau écrit `crew.watch.relief_late` v1 (`vessel`, `waiting` : le sortant, `late` : l'entrant, `waited_ticks`) au tick où l'attente prend fin. Ce fait est destiné à la règle du moral (`specs/regles/etat-des-equipiers.md`, proposée), qui le lira quand elle sera codée ; aucun effet n'est inventé ici. Si aucun veilleur ne suit (passerelle sans veilleur par construction, 3.3), le sortant part à la fin de sa veille, sans fait.

Exemple : la veille de la soignante commence à 08 h 00 ; partie de sa couchette une minute plus tôt, elle arrive à l'heure, et le navigateur part aussitôt. Si le commandant l'a envoyée à la soute à 07 h 30 pour 2 h, le navigateur attend jusqu'à 09 h 00, puis part ; `crew.watch.relief_late` porte 60 minutes d'attente.

### 3.6 Lecture

`Kernel::routine_of(character, tick)` rend `{ activity, room }` pour un équipier en routine, et rien sinon. `room_of` (`presence-a-bord.md`, 3.6) rend pour lui `InRoom` d'après cette routine. `Kernel::watchkeeper(vessel, tick)` rend le veilleur de la passerelle, ou aucun. Ces lectures ne coûtent ni fait ni mémoire par équipier : elles se calculent depuis l'équipage, le plan et les données.

### 3.7 Pauses hors de la pièce

Réponse de JF du 2026-12-05. Le temps d'un équipier en routine est découpé en fenêtres de `pause_toutes_les`, comptées depuis le début de son jour. Si son segment est d'une activité de `activite_avec_pause.json`, un tirage à compteur (racine du monde, équipier, bulle du vaisseau, numéro de fenêtre, type `Pause`) choisit dans chaque fenêtre une sorte de pause, parmi celles dont le genre a une pièce dans le plan, puis son début dans la fenêtre. Pendant `duree`, `routine_of` rend l'activité de la pause et la pièce de son genre (choisie comme en 3.4) ; ensuite, la pièce du segment. Une pause qui déborderait de son segment n'a pas lieu. La pause n'écrit aucun fait : le client anime l'aller et le retour (TS1).

Exemple : la mécanicienne travaille à la propulsion de 09 h 00 à 17 h 00 ; dans la fenêtre 10 h 00 – 12 h 00, le tirage donne `boire` à 10 h 47 : elle est au carré de 10 h 47 à 10 h 57, puis de retour à la propulsion.

## 4. Simplifications

| Simplification | Phénomène qui la remplacera |
| --- | --- |
| Heure de bord égale au temps du monde | heure de bord propre à chaque vaisseau, et son respect par le rythme circadien (`facteurs-humains.md`, section 1) |
| Horaires fixes, sans fatigue | horaires adaptés par le second selon la fatigue (`specs/regles/fatigue.md`) |
| Lieu de travail par métier seul | poste attribué par l'organisation, grade, lieu de vie (`2026-12-04-presence-a-bord.md`, section 2) |
| Cabine attribuée par rang dans l'équipage, partagée au-delà du nombre de cabines | cabine attribuée par l'organisation ou le commandant, selon le grade |
| Une pause tirée au hasard par fenêtre fixe | pauses selon la faim, la soif, la fatigue et les besoins (`specs/regles/etat-des-equipiers.md`) |

## 5. Invariants

- **RU-I1.** Un équipier en routine est, à tout tick, dans la pièce de son segment ou de sa pause (3.7).
- **RU-I2.** À tout tick, au plus un veilleur tient la passerelle d'un vaisseau ; si N × W couvre 24 h, exactement un.
- **RU-I3.** La routine n'écrit aucun fait, sauf `crew.watch.relief_late` quand un entrant hors routine fait attendre le sortant.
- **RU-I4.** La routine d'un tick ne dépend que de l'équipage, du plan, des données, de la racine de hasard et du tick : avancer d'un saut ou tick par tick donne la même chose.
- **RU-I5.** Métiers, genres, activités et durées ne viennent que des données.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| RU-T01 | 3.3, RU-I2 | Sur un vaisseau de test à six veilleurs, à chaque tick d'un jour, exactement un équipier est de veille, et chacun l'est pendant W ticks consécutifs. | propriété |
| RU-T02 | 3.3 | Avec deux veilleurs et un plafond lu dans les données, la passerelle est sans veilleur pendant 24 h moins 2 × plafond. | exemple |
| RU-T03 | 3.4 | Un veilleur de test enchaîne les segments de la journée de test, dans leurs pièces, et le segment « reste » comble le jour. | exemple |
| RU-T04 | 3.4 | Un métier à deux pièces partage son travail en deux parts égales ; un métier absent ou une pièce absente du plan donne la pièce de repli et un avertissement. | exemple |
| RU-T05 | 3.5, RU-I1 | Au changement de segment, l'équipier est dans la nouvelle pièce dès le premier tick du segment, sans fait. | exemple |
| RU-T11 | 3.5 | En routine, l'entrant est sur la passerelle au premier tick de sa veille, et `watchkeeper` change à ce tick ; sans veilleur suivant, le sortant part à la fin de sa veille. | exemple |
| RU-T12 | 3.5 | Un entrant sous un ordre fait attendre le sortant au plus l'attente maximale des données, puis `crew.watch.relief_late` porte le temps attendu ; s'il arrive avant, la veille change de main à son arrivée et le fait porte l'attente réelle. | exemple |
| RU-T06 | 3.2 | Un membre d'équipage contrôlé par un compte ne suit aucune routine et commence dans la pièce de départ de la présence à bord. | négatif |
| RU-T07 | RU-I3 | Avancer le monde de départ d'un jour, sans ordre, n'ajoute au FactLog aucun fait dû à la routine. | propriété |
| RU-T08 | RU-I4 | `routine_of` et `watchkeeper` rendent les mêmes valeurs après un saut d'un jour, tick par tick, ou par sauts tirés au hasard à compteur sur 5 racines. | métamorphique |
| RU-T09 | RU-I5 | Avec une journée type et une table de métiers changées dans les données de test, les pièces et horaires changent en conséquence ; `crates/kernel/src/routine.rs` ne contient aucun métier, genre ni activité littéral. | propriété |
| RU-T13 | 3.4 | Avec deux pièces d'un même genre et trois membres, le premier et le troisième vont dans la première pièce, le deuxième dans la seconde ; un membre seul prend la première. | exemple |
| RU-T14 | 3.7, RU-I1 | Avec une sorte de pause de test, un équipier au travail est dans la pièce de son genre pendant sa durée, au tick tiré, puis revient dans la pièce de son segment ; jamais pendant un segment sans pause. | exemple |
| RU-T15 | 3.7 | Une sorte dont le genre n'a aucune pièce dans le plan n'est jamais tirée ; sans sorte possible, aucune pause. | négatif |
| RU-T16 | 3.7, RU-I4 | Deux racines différentes donnent des pauses différentes ; la même racine, les mêmes, tick par tick ou par sauts. | métamorphique |
| RU-T10 | 3.1 | Une journée sans segment `watch`, ou avec deux segments « reste », est refusée au chargement avec `world.routine_invalid`. | négatif |

## 7. Cas limites

- Un équipage sans PNJ (joueur seul) : aucun veilleur, la passerelle est vide.
- Des segments dont la somme dépasse 24 h : le « reste » vaut 0. Si la somme sans lui dépasse 24 h, refus au chargement (`world.routine_invalid`).

## 8. Choix techniques (tranchés par Claude, signalés)

- Rang des veilleurs selon l'identifiant d'entité : stable, déterministe, sans donnée de plus.
- Racine du hasard des pauses portée par la routine et fixée par le FactLog à sa création, à l'état zéro, au rejeu et à la reprise : les lectures `room_of` n'ont pas à la transmettre.
- Avertissement, et non refus, pour une pièce absente : les 14 classes du catalogue n'ont pas toutes les mêmes pièces.

## 9. Questions ouvertes

Aucune.

## 10. Sources

Composant sans source de règle : valeurs statuées dans les données (3.1) ; référence `quartsmaritimes` à trouver (`docs/sources.bib`, a-verifier).
