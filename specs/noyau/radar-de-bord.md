# Composant : radar de bord, perçu depuis la passerelle et envoyé au client

- Statut : validée par JF le 2026-12-04
- Code : fait le 2026-12-04 ; précisions tirées du code en 3.3 et 3.4
- Date : 2026-12-04
- Porte visée : G3 (étape « le monde vivant, vu par le joueur », reprise du radar de bord)
- Décisions servies : `docs/decisions/2026-12-04-radar-de-bord.md` (RB1 à RB8, proposée) ; `docs/decisions/2026-12-03-perception-et-radar.md` (acceptée : PR3 plot identifié ou plot seul, PR4 observations envoyées et non conservées)
- Suppose : `specs/noyau/presence-a-bord.md` (validée), `specs/noyau/avance-du-monde.md` (validée), `specs/noyau/vol-et-carburant.md` (positions des vaisseaux), `specs/noyau/squelette-protocole.md`
- Source des règles : aucune ; statut DÉCISION DE CONCEPTION ; valeurs provisoires marquées dans les données

## 1. Objet

Montrer au joueur, sans qu'il demande rien, les vaisseaux qui entourent le sien. Exemple : le personnage du joueur est sur la passerelle d'un Polo en vol ; un cargo passe à 5 000 km sur l'avant-gauche. À chaque tick, le serveur envoie au client une image du radar : un plot à la position relative du cargo, avec sa classe et son immatriculation, puisque son transpondeur émet.

Hors périmètre : l'affichage dans le client (radar MFD, modèles 3D, PR5 : brique suivante) ; l'écran de trafic de la capitainerie ; couper le transpondeur (le plot seul existe dans le format, aucun vaisseau ne le produit encore, RB3) ; l'équipement radar et ses pannes (RB4) ; la vitesse des plots (RB6).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| radar vu depuis la passerelle, portée, tous émettent, tout vaisseau équipé, éteint à quai, amarrés invisibles, position relative, envoi à chaque tick | `2026-12-04-radar-de-bord.md`, RB1 à RB8 |
| plot identifié par classe et immatriculation ; observations envoyées, non conservées | `2026-12-03-perception-et-radar.md`, PR3, PR4 |
| le serveur n'envoie que ce que perçoit le personnage, jamais la vérité du moteur (A15) | `.claude/rules/noyau.md` |
| aucune donnée du monde dans le code ; aucune chaîne affichable (A12) | `CLAUDE.md` |
| coût borné du voisinage (MM-1) | `docs/decisions/2026-11-23-garde-fous-et-tests-massif.md` |

## 3. Comportement

### 3.1 Données

Une table du catalogue `convention_de_radar.json` (vue `specs/noyau/mcd/20-radar.mcd`), transmise au noyau comme fait de définition `radar.convention.defined` v1 :

| Colonne | Valeur | Statut |
| --- | --- | --- |
| `genre_de_consultation` | `bridge` : genre de la pièce d'où se voit le radar (RB1) | DÉCISION DE CONCEPTION |
| `portee` | 30 000 000 m (RB2, ramenée de 100 000 km à 30 000 km par JF le 2026-12-25) | CHOIX FICTIF, `provisoire` : portée unique, tout vaisseau équipé (RB4) ; `remplace_par` : portée de l'équipement radar et taille de la cible |

### 3.2 Image du radar

`Kernel::radar(character, time_ms)` rend, sans rien écrire :

- `Unavailable` si le personnage ne se tient pas dans une pièce du genre de consultation (`room_of`, présence à bord) : en chemin, dans une autre pièce, ou hors d'un vaisseau ;
- `Off` si son vaisseau est amarré (RB5) ;
- sinon `On { plots }` : un plot pour chaque autre vaisseau en vol (non amarré, RB8) dont la distance au sien est au plus la portée, positions prises à `time_ms` (`vessel_position`). Un plot porte la position relative `dx_m`, `dy_m` (vaisseau perçu moins vaisseau du personnage, en mètres entiers) et, transpondeur émettant, la clé de désignation de sa classe et son immatriculation (`permanent_identity`). Aucun identifiant d'entité n'est donné. Un radar passif ne donne que les plots dont le transpondeur émet (`interception.md`, 3 ter).

La distance est comparée au carré, en entiers sur 128 bits : aucun flottant, aucun débordement. Les plots sont triés par distance croissante, puis par immatriculation.

Un vaisseau amarré n'apparaît sur aucun radar, même à portée (RB8, réponse de JF à Q1).

### 3.3 Envoi par le serveur (RB7)

Après chaque pas de la tâche d'avance qui atteint un nouveau tick et rattrape l'horloge, le serveur signale le tick atteint aux sessions. Chaque session authentifiée calcule, sous le verrou du monde, l'image du radar de son personnage au tick atteint, et l'envoie sans requête :

```json
{"type": "radar", "tick": 812, "state": "on",
 "blips": [{"dx_m": -3200000, "dy_m": 4100000, "vessel_class": "vessel_class.polo", "registration": "CM0012-03"}]}
```

Le plot d'un vaisseau pirate identifié porte aussi `band`, le nom de sa bande (choix de JF du 2026-12-24).

`state` vaut `on`, `off` ou `unavailable` ; `blips` (les plots, terme du glossaire) est vide hors de `on`. Schéma : `schemas/protocol/radar.schema.json`. Pendant un rattrapage, seule l'image du dernier tick part : une image par réveil de la tâche, pas une par tick rattrapé. Une session non authentifiée ne reçoit rien. Le message porte des clés et des nombres, aucun texte (A12).

L'image n'est ni écrite au FactLog ni gardée par le serveur (PR4).

Le serveur publie le tick atteint sur un canal qui ne garde que la dernière valeur ; chaque session l'écoute à côté de ses trames entrantes. Côté client, une image reçue pendant l'attente d'une réponse est mise de côté (dernière image gardée), jamais prise pour la réponse.

### 3.4 Coût

Une image coûte une position par vaisseau du monde ; le serveur en calcule une par session authentifiée et par tick. Le monde de départ compte 2 391 vaisseaux : le coût par tick est mesuré par un test (RD-T08). Le voisinage par région viendra quand la mesure le demandera (consigne de JF : proportionner au risque).

Mesure du 2026-12-04 (RD-T08, release) : 1,1 ms par image pour un vaisseau parti de la Terre trois heures après le départ, avec 1 423 plots. Le temps de calcul est loin du seuil ; le volume envoyé (de l'ordre de 140 ko par image et par tick) est à surveiller.

## 4. Invariants

- **RD-I1.** Une image ne montre jamais le vaisseau du personnage lui-même, ni un vaisseau amarré.
- **RD-I2.** Un personnage hors du genre de consultation ne reçoit aucun plot ; un vaisseau amarré n'en montre aucun.
- **RD-I3.** Calculer une image n'écrit aucun fait et ne change pas l'état du monde.
- **RD-I4.** Genre de consultation et portée ne viennent que des données.
- **RD-I5.** Aucun identifiant d'entité d'un autre vaisseau ne part vers le client.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| RD-T01 | 3.2, RD-I1 | Sur un monde de test, un membre d'équipage sur la pièce de consultation d'un vaisseau en vol voit un vaisseau à portée, avec position relative, clé de classe et immatriculation, ne voit pas un vaisseau hors de portée, ni un vaisseau amarré, ni le sien. | exemple |
| RD-T02 | RD-I2 | Le même personnage, vaisseau amarré, a l'état `Off` sans plot ; en chemin ou dans une autre pièce, l'état `Unavailable`. | négatif |
| RD-T03 | 3.2 | Un vaisseau exactement à la portée est vu ; un mètre au-delà, non ; des coordonnées extrêmes ne débordent pas. | propriété |
| RD-T04 | RD-I4 | Une portée et un genre de consultation changés dans les données de test changent l'image ; le composant ne contient aucun genre littéral. | propriété |
| RD-T05 | RD-I3 | Calculer des images à plusieurs ticks laisse le FactLog et l'instantané de l'état inchangés. | négatif |
| RD-T06 | 3.3 | Après un pas de la tâche qui atteint un nouveau tick, une session authentifiée reçoit une image, une seule même après un rattrapage de plusieurs tranches, au tick atteint ; une session non authentifiée n'en reçoit pas. | exemple |
| RD-T07 | RD-I5, 3.3 | Le message `radar` est conforme à son schéma de protocole et ne contient aucun identifiant d'entité. | propriété |
| RD-T08 | 3.4 | Sur le monde de départ, une image se calcule en moins de 50 ms en release pour un personnage sur une passerelle (mesure, rapportée). | propriété |

## 6. Cas limites

- Vaisseau à la dérive ou en attente : en vol au sens de RB5, son radar fonctionne.
- Vaisseau sans position calculable (classe inconnue) : il n'apparaît pas ; l'erreur n'interrompt pas l'image.
- Deux vaisseaux au même point : deux plots de même position, triés par immatriculation.

## 7. Questions ouvertes

- **Q1** (tranchée par JF le 2026-12-04) : un vaisseau amarré n'apparaît pas (RB8).

## 8. Sources

Composant sans source de règle : valeurs statuées dans les données (3.1).
