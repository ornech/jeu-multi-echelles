# Composant du noyau : vol et carburant

- Statut : validée par JF le 2026-11-28 ; amendée le même jour à sa demande : destination programmable à la dérive (§3.2, 3.4, 3.9) ; trajectoire et valeurs de contrôle remplacées par `specs/noyau/trajectoire-a-bascule-libre.md` (validée par JF le 2026-11-28)
- Code : fait le 2026-11-28 ; précisions tirées du code en §3.1, 3.8 et 3.9
- Amendement du 2026-12-03, à la demande de JF : la convention de vol (unité, motifs, propriétés lues) passe dans les données (§3.1, 3.3, 3.9, FL-I7, FL-T14)
- Date : 2026-11-28
- Porte visée : aucune en propre ; deuxième spécification du transport de marchandises
- Met en œuvre `docs/decisions/2026-11-28-vol-carburant-et-panne.md` et `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md` (acceptées), et `docs/decisions/2026-11-28-arrivee-et-amarrage.md` (acceptée)
- Suppose : `specs/noyau/positions-orbitales.md`, `specs/noyau/cargaison.md`, `specs/noyau/credits-et-achats.md`, `specs/noyau/conservation.md`
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION ; sourçage écarté par JF le 2026-11-28

## 1. Objet

Faire voler un vaisseau d'une station à une autre : une destination est programmée dans son système, il part, brûle son carburant au fil du vol, arrive puis s'amarre automatiquement, ou tombe en panne sèche et dérive.

Le composant ne décide rien : qui part, quand, vers où et qui fait le plein relève du service de ravitaillement.

Hors périmètre : service de ravitaillement ; seconde station dans le monde de référence ; rendez-vous et secours ; programmation en vol (navigation) ; carburant comme bien du marché ; docks en nombre limité, contrôle, attente et séquence d'approche (`docs/decisions/2026-11-28-approche-et-controle-de-station.md`) ; inscription des vols au journal de bord par le robot ; ce qu'un personnage sait d'un vaisseau ; envoi au client ; carte.

Le fait `vessel.departure.occurred` v1, utilisé par le journal de bord, reste inchangé et n'est pas un départ au sens de ce composant.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| ce qui se compte est entier ; lois de conservation testées | `specs/noyau/conservation.md`, CO-I1, CO-I2 |
| noyau déterministe, sans flottant | `CLAUDE.md` ; `specs/noyau/outillage-du-depot.md`, SD-I3 |
| consommation au fil du vol, accélération libre, panne, dérive | `docs/decisions/2026-11-28-vol-carburant-et-panne.md` |
| destination programmée, amarrage automatique, réservoir vide | `docs/decisions/2026-11-28-arrivee-et-amarrage.md` |
| accélération maximale ; durée du trajet | `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md` ; `specs/noyau/positions-orbitales.md`, section 3.6 |
| position à la demande, sans fait par tick | ex-C12-T01, T02, T04 ; `docs/decisions/2026-11-30-revue-des-cas-usage.md` |
| aucune donnée du monde dans le code ; aucune chaîne affichable (A12) | décisions correspondantes |

## 3. Comportement

### 3.1 Données

| Donnée | Contenu | Fichier | Statut de la valeur |
| --- | --- | --- | --- |
| unité `fuel` | désignation, 0 décimale : un kilogramme de carburant | `data/catalogue/unite.json` | DÉCISION DE CONCEPTION |
| motifs `fuel.initial`, `fuel.refuel` (création), `fuel.burn` (destruction) | désignation, sens | `data/catalogue/motif_comptable.json` | — |
| limite de vol | accélération maximale : 9 810 mm/s² | `data/catalogue/limite_de_vol.json` | DÉCISION DE CONCEPTION |
| convention de vol | identifiants lus par le composant : unité des réservoirs (`fuel`), motifs du plein initial, du plein et de la combustion, propriétés de masse, de poussée, de vitesse d'éjection, de capacité du réservoir et de capacité de caisson | `data/catalogue/convention_de_vol.json` | DÉCISION DE CONCEPTION |
| plein initial | vaisseau, unité, quantité en kg, statut, source ; au plus un par vaisseau | `data/monde-reference/plein_initial.json` | Aube et Navette : 24 000 kg chacune, CHOIX FICTIF |

Vue 14, « vol », du modèle de données : entités LIMITE_DE_VOL et CONVENTION_DE_VOL ; association REMPLIR_AU_DÉPART entre un vaisseau et une unité, portant la quantité, le statut et la source, unique par vaisseau, table « plein_initial ».

Le chargeur refuse un plein initial exprimé dans une autre unité que celle de la convention de vol.

Les propriétés lues sur un vaisseau sont celles que nomme la convention de vol : aujourd'hui `mass`, `thrust`, `exhaust_velocity` et `fuel_capacity` (`specs/noyau/calibrage-du-cargo-temoin.md`). Renommer une unité, un motif ou une propriété se fait dans les données, sans toucher au code. Le noyau refuse une convention dont l'unité n'est pas définie ou dont un motif est absent ou de mauvais sens ; une propriété absente est refusée là où un vaisseau est lu.

### 3.2 États d'un vaisseau

| État | Entrée | Sortie |
| --- | --- | --- |
| à quai (station) | immatriculation, amarrage | départ |
| en vol (origine, destination) | départ | arrivée ou panne sèche |
| en approche (station) | arrivée | amarrage, au même tick |
| à la dérive | panne sèche | aucune dans ce composant |

On programme une destination à quai et à la dérive ; en vol et en approche, cela vient avec les modules qui les font durer ou les calculent. La panne n'a qu'un effet : le vaisseau dérive. Elle n'efface pas la destination programmée et n'interdit pas d'en programmer une autre. Chargement, déchargement et achat gardent leur condition : vaisseau à quai. Un vol ne change pas le contenu des caissons.

### 3.3 Faits

Genre `world`, émetteur : moteur du monde, version 1, champs entiers à plat sauf la définition.

| Type | Champs | Origine |
| --- | --- | --- |
| `flight.convention.defined` (définition) | unité, trois motifs, cinq propriétés, motif de création | amorçage, après les unités |
| `flight.limit.defined` (définition) | accélération maximale, motif de création | amorçage |
| `vessel.tank.filled` | vaisseau, quantité | amorçage, scénario |
| `vessel.refuel.completed` | vaisseau, station, quantité | source |
| `vessel.destination.programmed` | vaisseau, destination, accélération | source |
| `vessel.flight.arrived` | vaisseau, station, heure d'arrivée (ms), carburant brûlé | écrit par le moteur |
| `vessel.flight.exhausted` | vaisseau, heure de la panne (ms), carburant brûlé, position x et y (m), vitesse x et y (mm/s) | écrit par le moteur |
| `vessel.docking.completed` | vaisseau, station | écrit par le moteur |

Les faits « source » sont injectés par un scénario ou un test ; leur producteur en jeu est spécifié avec le service de ravitaillement. Les trois faits du moteur ne peuvent pas être injectés ; l'arrivée et la panne ont pour cause la programmation, l'amarrage a pour cause l'arrivée. Aucune règle n'émet ces faits.

`vessel.flight.exhausted` suffit à lui seul pour situer ensuite le vaisseau (rendez-vous).

### 3.4 Programmation et départ

Programmer une destination fait partir le vaisseau. À réservoir vide, la destination est programmée et rien ne bouge ; un plein ne le fait pas partir, il faut programmer à nouveau.

Heure de départ : tick du fait × durée du tick.

1. Origine : la station où le vaisseau est à quai.
2. Masse au départ *m₀* = masse du vaisseau + contenus des caissons de ses soutes + carburant à bord. L'unité de la masse doit être celle de la capacité d'un caisson.
3. Accélération demandée *a* (mm/s², entier) : de 1 au plus petit de la limite de vol et de poussée × 1 000 / *m₀*, arrondi vers le bas. Au-delà, refus.
4. Durée *T*, heure d'arrivée et longueur *L* : estimation de `specs/noyau/positions-orbitales.md`, section 3.6.
5. S'il reste du carburant, le vaisseau quitte le quai.

À la dérive, le réservoir est vide : la destination est enregistrée et la trajectoire ne change pas. Sans station d'origine, aucun trajet n'est estimé ; les bornes de l'accélération s'appliquent et la destination doit être un lieu rattaché à un corps.

### 3.5 Consommation

La poussée tient l'accélération *a* constante, à l'aller comme au freinage. Après *t* ms de vol, avec *v* la vitesse d'éjection en m/s :

    brûlé(t) = m₀ × (1 − exp(−a × t / (v × 1 000 000)))

La quantité retirée du réservoir est ce nombre arrondi au kilogramme supérieur.

À la date *T* :

- si brûlé(*T*) ne dépasse pas le carburant à bord *f*, le vol **arrive** ;
- sinon le réservoir se vide à *t_p*, première milliseconde où brûlé(*t*) atteint *f* : **panne sèche**.

Le moteur écrit le fait au premier tick qui atteint la date (arrivée ou panne), et au plus tôt au tick suivant le départ. À un même tick, ces faits suivent les échéances des stations, par identifiant de vaisseau. L'amarrage suit chaque arrivée au même tick. Le grand livre détruit alors la quantité brûlée, au motif `fuel.burn` : à la panne, tout le réservoir.

### 3.6 Position et dérive

En vol, la position et la vitesse sont celles de `specs/noyau/trajectoire-a-bascule-libre.md`, section 3.3.

À la panne, la position et le vecteur vitesse sont figés dans le fait. Ensuite : position = position de la panne + vitesse × temps écoulé. La vitesse ne change plus.

Un vaisseau à quai ou en approche est à la position de sa station.

### 3.7 Plein et amarrage

Le **plein** ajoute au réservoir d'un vaisseau à quai une quantité comprise entre 1 kg et la place libre, au motif `fuel.refuel`, sans prix ni réserve.

L'**amarrage** est automatique : le moteur met à quai à destination le vaisseau qui vient d'arriver. C'est la séquence la plus courte, celle des PNJ sans joueur dans le secteur ; rien ne le refuse ni ne le retarde. La présence d'un joueur n'est pas encore prise en compte.

### 3.8 Requêtes

Aucune n'écrit de fait.

| Requête | Résultat |
| --- | --- |
| état d'un vaisseau | état et lieux de la section 3.2 ; destination programmée, effacée à l'arrivée |
| carburant à bord à l'heure *t* | réservoir, moins le brûlé arrondi si le vaisseau est en vol |
| position à l'heure *t* | point du plan commun (section 3.6) |

Pour un vol dont le fait d'arrivée ou de panne n'est pas encore écrit, une heure postérieure à cette date est ramenée à elle. Une heure antérieure à l'entrée dans l'état courant est refusée. La position d'un vaisseau à quai à une station sans corps est refusée (`travel_unattached_place`).

### 3.9 Refus

Un fait refusé ne change ni l'état ni le FactLog.

| Code | Fait | Cas |
| --- | --- | --- |
| `flight_limit_exists`, `flight_bad_limit` | limite | seconde limite ; valeur nulle ou négative |
| `flight_convention_exists`, `flight_unit_undefined`, `unknown_reason` | convention | seconde convention ; unité non définie ; motif absent ou de mauvais sens |
| `flight_unknown_vessel` | tous, requêtes | vaisseau non immatriculé |
| `flight_unit_undefined` | plein initial, plein | convention de vol non définie |
| `unknown_reason` | plein initial, plein, programmation | motif absent du registre ou de mauvais sens |
| `flight_tank_exists` | plein initial | réservoir déjà rempli au départ |
| `flight_bad_quantity` | pleins | quantité négative (plein initial), nulle ou négative (plein), ou au-delà de la capacité |
| `flight_not_moored` | programmation | vaisseau en vol ou en approche |
| `flight_not_moored_here` | plein | vaisseau pas à quai à cette station |
| `flight_limit_undefined` | programmation | aucune limite de vol |
| `flight_bad_acceleration` | programmation | accélération nulle ou négative |
| `flight_acceleration_too_high` | programmation | au-delà du maximum de la section 3.4 |
| `flight_unit_mismatch` | programmation | unité de masse différente de celle des caissons |
| `flight_bad_time` | requêtes | heure antérieure à l'état courant |

Une programmation reprend aussi les refus d'une estimation de trajet (`travel_…`, `space_unknown_place`) et ceux d'une propriété de vaisseau (`vessel_property_…`). Un résultat hors d'un entier est `depassement`, y compris la somme des réservoirs lors d'un plein.

### 3.10 Précision

Calcul entier ou en virgule fixe, sans bibliothèque nouvelle. Écarts maximaux aux références figées dans les tests :

| Grandeur | Écart |
| --- | --- |
| carburant brûlé | 1 kg |
| heure de la panne | 20 ms |
| position à la panne | 500 m |
| chaque composante de la vitesse | 1 m/s |

### 3.11 Valeurs de contrôle

`specs/noyau/trajectoire-a-bascule-libre.md`, section 3.5 ; écarts de la section 3.10.

## 4. Simplifications

| Identifiant | Simplification (provisoire) | Remplacée par |
| --- | --- | --- |
| `free_refuel` | plein sans prix ni réserve | le carburant, bien du marché |
| `constant_acceleration` | poussée réglée à tout instant, inversion des réacteurs à la bascule sans durée (`2026-12-04-inversion-des-reacteurs.md`) | profil de manœuvres |
| `drift_straight_line` | vaisseau à sec en ligne droite, gravité ignorée | trajectoire sous gravité |
| `approach_at_station` | un vaisseau en approche est au point de la station | manœuvres d'approche |
| `instant_docking` | amarrage immédiat, sans contrôle, joueur présent ou non | machine à états des joueurs, suivie aussi par les PNJ quand un joueur est dans le secteur |
| `unlimited_docks` | une station reçoit tout vaisseau | docks en nombre limité et attente en orbite |
| `whole_kilogram` | brûlé arrondi au kilogramme supérieur | unité plus fine |

S'ajoutent les simplifications du trajet (`specs/noyau/positions-orbitales.md`, section 3.7).

## 5. Invariants

- **FL-I1** Pour chaque vaisseau, plein initial + pleins = carburant à bord + carburant détruit.
- **FL-I2** Le carburant à bord reste entre 0 et la capacité.
- **FL-I3** Un vaisseau immatriculé est dans un seul état.
- **FL-I4** Un départ est suivi d'une arrivée ou d'une panne, jamais des deux, jamais deux fois.
- **FL-I5** Mêmes faits, mêmes états, au rejeu complet comme depuis un instantané, y compris les faits écrits par le moteur.
- **FL-I6** Une requête ne change ni l'état ni le FactLog.
- **FL-I7** Aucune limite, masse, quantité ou station n'est écrite dans le code, ni aucun identifiant du catalogue : l'unité, les trois motifs et les propriétés lues viennent de la convention de vol.
- **FL-I8** Un monde sans plein ni limite de vol garde les empreintes de référence figées.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| FL-T01 | 3.1 | Le monde de référence charge la limite et remplit l'Aube et la Navette à 24 000 kg chacune. | acceptation |
| FL-T02 | 3.5, 3.11 | Les cas de contrôle sont retrouvés aux écarts de la section 3.10 près. | exemple |
| FL-T03 | 3.5 | Sur des départs tirés au hasard, le brûlé croît avec le temps et ne dépasse ni le réservoir ni la masse. | propriété |
| FL-T04 | FL-I1, FL-I2 | Sur des suites tirées au hasard de pleins et de programmations, le bilan du carburant est nul et borné après chaque fait. | propriété |
| FL-T05 | FL-I3, FL-I4 | Sur les mêmes suites, chaque vaisseau a un seul état et chaque départ une seule fin. | propriété |
| FL-T06 | 3.4 | L'accélération maximale est acceptée et le millimètre au-dessus refusé, à vide comme chargé. | propriété |
| FL-T07 | 3.6 | La position en vol part de l'origine, finit à la destination ; après la panne, elle avance à vitesse constante. | propriété |
| FL-T08 | 3.5 | Le fait de fin tombe au premier tick qui atteint sa date, après les échéances de station du même tick ; l'amarrage suit au même tick. | exemple |
| FL-T09 | 3.9 | Chaque code de refus est obtenu, l'état et le FactLog restant inchangés. | négatif |
| FL-T10 | FL-I5 | Rejeu complet et rejeu depuis un instantané pris en vol donnent les mêmes faits. | métamorphique |
| FL-T11 | FL-I6 | Après des milliers de requêtes, FactLog et instantané sont inchangés. | métamorphique |
| FL-T12 | FL-I8 | Les empreintes de référence existantes sont inchangées. | porte |
| FL-T13 | 3.1 | Le chargeur refuse un plein sans statut, négatif, décimal, d'un vaisseau inconnu, au-delà de la capacité, ou double. | négatif |
| FL-T14 | FL-I7 | La garde des identifiants ne trouve dans le composant aucun identifiant de donnée, pas même ceux de la convention. | négatif |
| FL-T15 | 3.4 | À réservoir vide, à quai ou à la dérive, la destination est programmée et rien ne bouge ; à quai, un plein ne fait pas partir. | exemple |

## 7. Scénarios d'acceptation

À écrire en Gherkin après validation.

| Id | Règle |
| --- | --- |
| FL-S1 | un vol brûle du carburant ; à l'arrivée, le vaisseau s'amarre automatiquement |
| FL-S2 | un achat est reçu par l'acheteuse une fois le vaisseau amarré chez elle (complète CA-S4) |
| FL-S3 | un départ avec trop peu de carburant finit en panne sèche ; le vaisseau dérive en ligne droite et reste programmable |
| FL-S4 | un départ impossible est refusé : accélération trop forte, vaisseau déjà en vol |
| FL-S5 | le plein à quai remplit le réservoir sans dépasser sa capacité |
| FL-S6 | à réservoir vide, la destination est programmée et le vaisseau reste à quai |

Le monde de référence n'a qu'une station rattachée : les scénarios créent la seconde.

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| vol | `Flight` |
| destination programmée | `programmed destination` |
| départ, arrivée | `departure`, `arrival` |
| en approche | `approaching` |
| amarrage | `docking` |
| panne sèche | `fuel exhaustion` |
| à la dérive | `adrift` |
| plein | `refuel` |
| limite de vol | `flight limit` |
| convention de vol | `flight convention` |

## 9. Sources

Aucune : DÉCISION DE CONCEPTION. La formule de consommation est l'équation de la fusée, admise sans source par la décision du vol.
