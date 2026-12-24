# Composant : ordre de départ donné depuis le poste du pilote

- Statut : validée par Claude sur délégation de JF du 2026-11-24, sur les réponses de JF du 2026-12-04 aux questions fermées (« celui au poste » ; « toutes les stations possédant un dock, avec une recherche par quelques caractères » ; « accélération choisie au MFD »)
- Date : 2026-12-04
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Origine : demande de JF du 2026-12-04 : « Comment mettre en place le plus rapidement possible un mécanisme de navigation afin que le vaisseau du joueur se déplace dans le monde ? », puis « Je valide. Oui. »
- Modifie : `specs/noyau/vue-pilote.md`, VP-I3 (la vue pilote envoie une intention, l'ordre de départ, et rien d'autre) et 3.3 (message `sky` : liste des docks) ; `specs/noyau/mfd-pilote.md`, 3.1 (`berth`, `max_acceleration_mm_s2`) et 3.2 (page PLAN ajoutée aux touches de page) ; `schemas/facts/vessel.destination.programmed.v1.schema.json` (émetteur `intent-validator` ajouté)
- Suppose : `specs/noyau/vol-et-carburant.md` (programmation et départ), `specs/noyau/attente-et-docks.md`, `specs/noyau/presence-a-bord.md` (intention et poste), `specs/noyau/mfd-pilote.md`
- Source des règles : aucune règle nouvelle sur le vol ; la programmation, sa consommation et ses refus sont ceux de `vol-et-carburant.md`. Conditions de l'ordre : DÉCISION DE CONCEPTION (réponses de JF du 2026-12-04). Crans d'accélération proposés : réglage d'affichage du client, non valeur du monde.

## 1. Objet

Le joueur fait partir son vaisseau vers une station. Le noyau sait déjà faire voler un vaisseau (trajectoire à bascule libre, carburant, arrivée, amarrage ou attente) : il manquait l'ordre du joueur.

Exemple : Alma est au poste de la passerelle de l'Aube, à quai à la Station capitale de Kourou. Sous un MFD, elle choisit la page PLAN, appuie sur RECH., tape « tyc » : la liste montre « Colonie de Tycho (Lune) ». Elle règle ACC sur 2 m/s² ; la page affiche une durée d'environ 4 h 20 et le carburant prévu à l'arrivée. Elle appuie sur DÉPART. Au tick suivant, NAV montre le vol, PROP la poussée, le pare-brise la Lune devant ; les autres vaisseaux voient l'Aube partir sur leur radar.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| l'ordre vient du personnage au poste de la passerelle | réponse de JF du 2026-12-04 |
| destinations : toutes les stations ayant au moins un dock ; recherche par quelques caractères | réponse de JF du 2026-12-04 |
| accélération choisie au MFD | réponse de JF du 2026-12-04 |
| aucun acteur n'émet de fait : une intention, validée | CLAUDE.md ; `docs/architecture.md` |
| le client n'affiche que ce que le serveur envoie (A15) ; aucune chaîne en dur (A12) | `docs/decisions/2026-11-20-frontiere-client.md` |

## 3. Comportement

### 3.1 Intention `vessel.departure.order` v1

Charge utile, sans identifiant d'entité :

| Champ | Contenu |
| --- | --- |
| `destination` | nom de la station, tel que le donne la liste des docks (3.3) |
| `acceleration_mm_s2` | accélération voulue, entier positif, mm/s² |

Schéma : `schemas/intents/vessel.departure.order.v1.schema.json`.

### 3.2 Validation par le noyau

Dans l'ordre ; le premier refus l'emporte. Un refus n'écrit aucun fait.

1. Le personnage est celui de la session ; sinon `intent.character_session_mismatch` (existant).
2. Le personnage est dans une pièce du genre de la vue pilote, à bord d'un vaisseau : même condition que la vue pilote et le radar. Sinon `departure.not_at_console`.
3. Le nom désigne exactement un lieu ayant au moins un dock (`attente-et-docks.md`) et rattaché à un corps. Sinon `departure.unknown_destination`.
4. Ce lieu n'est pas celui où le vaisseau est à quai ou en attente. Sinon `departure.same_place`.
5. Le vaisseau est à quai, en attente ou à la dérive (`vol-et-carburant.md`, 3.2). En vol ou en approche : `departure.in_flight`.
6. Aucun autre joueur du vaisseau ne marche dans la station où il est à quai ; un joueur déconnecté ne compte pas. Sinon `departure.player_ashore`.
7. L'accélération respecte les bornes de `vol-et-carburant.md`, 3.4 : de 1 mm/s² au plus petit de la limite de vol et de poussée × 1 000 / *m₀*. Sinon `departure.bad_acceleration`.
8. La station tourne autour d'un autre corps central que le point de départ (par exemple de la Terre vers Mars) : le noyau ne sait pas encore calculer ce trajet (`positions-orbitales.md`, refus `travel_different_center`). Refus `departure.out_of_reach`.
9. Tout autre refus de la programmation (propriété absente, estimation du trajet impossible, dépassement) : `departure.refused`.

Acceptée, l'intention produit le fait existant `vessel.destination.programmed` v1 (vaisseau, destination, accélération), émis par le validateur d'intentions, d'auteur le personnage, `produced_by` l'intention. Sa conséquence est celle d'aujourd'hui : départ s'il reste du carburant, consommation, arrivée ou panne sèche, amarrage ou attente. Réservoir vide : la destination est enregistrée et rien ne bouge (`vol-et-carburant.md`, 3.4) ; la page PLAN le dit avant l'ordre.

Le schéma du fait ajoute `intent-validator` à ses émetteurs ; `world-engine` reste (service de ravitaillement).

Une intention rejouée (même identifiant) donne le même statut, comme `character.room.move`.

### 3.3 Ce que le serveur envoie en plus

- **`sky`** porte `docks` : un élément par lieu ayant au moins un dock et rattaché à un corps, dans l'ordre des noms : `name` (nom du lieu) et `body` (clé de libellé du corps), et, pour un établissement au sol, `latitude_ndeg` (latitude en nanodegrés, pour l'affichage du globe : `vue-pilote.md`, 3.5). Envoyé une fois, comme le reste du ciel. Sur le monde de départ : 46 stations.
- **`pilot`**, bloc `vessel`, porte en plus :
  - `berth` : nom de la station où le vaisseau est à quai ou en attente ; absent en vol ou à la dérive ;
  - `max_acceleration_mm_s2` : l'accélération maximale permise à la masse actuelle (borne du point 7).

### 3.4 Page PLAN du MFD

La touche de page PLAN s'ajoute après COMM (`client/data/pilote.json`). La page montre :

- la ligne de recherche et, dessous, au plus 12 stations dont le nom ou le libellé du corps contient le texte tapé, sans tenir compte de la casse ni des accents ; la station choisie est mise en évidence ; la station de `berth` n'apparaît pas ;
- pour la station choisie : son corps, la distance actuelle, la durée et le carburant brûlé estimés à l'accélération réglée, le carburant restant à l'arrivée, ou « PANNE SÈCHE PRÉVUE » s'il manque ;
- « HORS DE PORTÉE » au lieu de l'estimation quand le corps central de la station (son corps, ou le centre de celui-ci donné par `sky`) n'est pas le repère `frame` du vaisseau ; DÉPART est alors inactive ;
- la dernière réponse à un ordre : « ORDRE ACCEPTÉ » ou le texte du refus.

Touches latérales :

| Touche | Effet |
| --- | --- |
| RECH. | ouvre la saisie : les caractères tapés vont à la recherche, Retour arrière efface, Entrée ou Échap ferment la saisie ; pendant la saisie, E et Échap n'ont pas leur effet habituel |
| DEST ▲ / DEST ▼ | station précédente ou suivante de la liste filtrée |
| ACC − / ACC + | cran précédent ou suivant de `accelerations_mm_s2` (`client/data/pilote.json`), parmi ceux qui ne dépassent pas `max_acceleration_mm_s2` |
| DÉPART | envoie l'ordre pour la station choisie et le cran réglé ; inactive sans station choisie ou hors de portée |

Les crans de départ : 500, 1 000, 2 000, 3 000, 5 000 et 9 810 mm/s² ; réglage d'affichage, non valeur du monde. Le cran réglé à l'ouverture est le plus grand permis qui ne dépasse pas 1 000 mm/s².

**Estimation de la page.** Calcul d'affichage du client : la distance *L* va du vaisseau au corps de la station, positions calculées depuis `sky` à l'heure affichée ; durée ≈ 2 √(*L*/*a*) ; carburant brûlé ≈ *m₀* (1 − exp(−*a T* / *v*)). Les valeurs sont précédées de « ≈ ». Le noyau seul tranche, à l'ordre, avec son estimation de `positions-orbitales.md`, 3.6.

### 3.5 Chemin de l'ordre

Le client lance l'agent `client depart --to <nom> --acceleration <mm/s²>`, comme `client move` pour une pièce. L'agent soumet l'intention et écrit la réponse ; le client l'affiche sur la page PLAN. Le vol se voit ensuite par les messages `pilot` poussés à chaque tick.

## 4. Simplifications

| Simplification | Phénomène qui la remplacera |
| --- | --- |
| toute station à dock est proposée, connue ou non du personnage | connaissance des lieux par le personnage (croyances, A15) |
| tout personnage au poste peut donner l'ordre | rôles à bord (commandant, pilote) |
| départ immédiat, sans autorisation de la station | contrôle de station et séquence d'approche (`2026-11-28-approche-et-controle-de-station.md`) |
| aucun vol entre deux corps centraux (Terre vers Mars ou la ceinture) | trajet interplanétaire, à spécifier |

## 5. Invariants

- **OD-I1.** Un ordre accepté produit exactement un fait, `vessel.destination.programmed`, d'auteur le personnage ; un ordre refusé n'en produit aucun.
- **OD-I2.** Le noyau n'accepte que des destinations de la liste `docks` envoyée au client.
- **OD-I3.** Aucun nom de station, de corps ni de classe dans le code ni les tests ; chaque texte affiché vient de `client/locale/fr.po`.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| OD-T01 | 3.2, OD-I1 | Sur un monde de test, un personnage au poste d'un vaisseau à quai ordonne le départ vers une autre station à dock : un fait `vessel.destination.programmed` est écrit, d'auteur le personnage ; l'image du pilote montre ensuite le vol vers cette station. | exemple |
| OD-T02 | 3.2 | Chaque refus (hors du poste, nom inconnu ou sans dock, même station, en vol, accélération nulle ou au-delà du maximum, autre corps central) donne son code et n'écrit aucun fait. | négatif |
| OD-T03 | 3.2 | Le rejeu du FactLog reproduit le vol ; la même intention soumise deux fois donne le même statut. | propriété |
| OD-T04 | 3.3, OD-I2 | Sur le monde de départ, `docks` liste exactement les lieux à dock rattachés à un corps, noms uniques ; `berth` et `max_acceleration_mm_s2` sont présents à quai. | exemple |
| OD-T05 | 3.5 | De bout en bout, `client depart` vers une station de `docks` est accepté, et le message `pilot` suivant porte le vol. | exemple |
| OD-T06 | 3.4 | La recherche filtre sans casse ni accents, exclut `berth` ; DEST parcourt la liste ; ACC ne propose aucun cran au-delà du maximum ; DÉPART appelle l'agent avec le nom et le cran réglés et affiche sa réponse. | exemple |
| OD-T07 | 3.4, OD-I3 | Les scripts ne nomment aucune station, corps ni classe ; chaque texte de la page vient de `fr.po`. | propriété |
| OD-T08 | 3.1, 3.3 | L'intention, `sky` et `pilot` sont conformes à leurs schémas ; l'exemple de protocole fait l'aller-retour. | exemple |

## 7. Cas limites

- Deux stations de même nom : aucune aujourd'hui (OD-T04 le vérifie) ; le noyau refuserait le nom ambigu (`departure.unknown_destination`).
- À la dérive : l'ordre est accepté, la destination enregistrée, le vaisseau ne bouge pas (réservoir vide).
- Classe non amarrable : le départ est permis ; à l'arrivée, le vaisseau passe en attente (`attente-et-docks.md`).

## 8. Choix techniques (tranchés par Claude, signalés)

- **Préfixe** OD (ordre de départ).
- **Nom plutôt qu'identifiant** : le client ne reçoit aucun identifiant d'entité ; les noms des stations à dock sont uniques.
- **Fait existant** : l'ordre réutilise `vessel.destination.programmed` au lieu d'un nouveau type ; seule la liste de ses émetteurs change.
- **Page à part** : PLAN plutôt que des touches de NAV, dont les côtés sont déjà occupés.
- **Refus `departure.out_of_reach`** (ajouté le 2026-12-04, à l'écriture d'OD-T05) : le noyau refusait déjà ce trajet ; le code distinct permet au joueur de comprendre, et la page l'annonce avant l'ordre.

## 9. Questions ouvertes

Aucune.

## 10. Sources

Aucune : affichage et conditions de conception. L'estimation de la page reprend l'équation de la fusée et le trajet à accélération constante, déjà utilisés par `vol-et-carburant.md`.
