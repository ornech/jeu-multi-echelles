# Composant du noyau : manutention et chargement (B5)

- Statut : validée par JF le 2026-12-11
- Date : 2026-12-11
- Code : `crates/kernel/src/handling.rs` (nouveau), `crates/kernel/src/cargo.rs`, `crates/kernel/src/flight.rs`, client : vue du bord, MFD cargo (B6)
- Porte visée : jalon Commerce, bloc B5 (`docs/decisions/2026-12-10-jalon-commerce.md`, ordre A9)
- Suppose : `specs/noyau/conteneurs.md` (B4), `specs/noyau/cargaison.md`, `specs/noyau/ordres-a-l-equipage.md`
- Source des règles : référentiel du jalon Commerce (session du 2026-12-10), bloc B5 ; décisions A8 et A11

## 1. Objet

Un conteneur déposé sur le tarmac (B4) doit entrer dans la soute, y être arrimé, puis en sortir. Le noyau tient l'état vrai de cette manutention : l'état de la rampe, l'état de chaque emplacement de la soute, la tâche en cours et son résultat. Le client montre la manutention (exosquelette, rampe, indicateurs) ; il ne décide de rien.

La marche, la prise et le guidage sont de l'affichage (client). Le noyau ne reçoit que la tâche et ses pièces : début, fin, annulation (décision « tâches au serveur », 2026-12-05).

## 2. Périmètre

Dans le périmètre : exosquelette comme équipement ; rampe ; emplacements numérotés de la soute ; verrouillage ; tâche de manutention du joueur ou d'un équipier, avec exclusion mutuelle ; annulation ; déchargement ; décollage non arrimé et ses dommages.

Hors périmètre : modèles 3D, animations, sons (le noyau n'en porte aucun, voir section 8) ; contrôle à destination (B7) ; MFD cargo, intercom et Datapad comme interfaces (B6, B8) : ils n'émettent que des intentions de la section 4 ; masse de la cargaison en vol (A8, sans effet).

## 3. Règles

### 3.1 Exosquelette

- R1. L'exosquelette est un **modèle d'équipement** du catalogue (`data/catalogue/equipements/`), installé à bord d'un vaisseau. Le nombre d'exosquelettes d'un vaisseau est celui de ses installations de ce modèle ; il ne se code pas.
- R2. Un exosquelette est **libre** ou **utilisé par** un personnage. La restitution est un fait : un exosquelette utilisé ne se libère que par la fin ou l'annulation de la tâche qui l'utilise.

### 3.2 Rampe

- R3. La rampe d'un vaisseau a quatre états : fermée, en ouverture, ouverte, en fermeture. Les états de mouvement durent un nombre de ticks tiré d'une valeur de catalogue (provisoire, CHOIX FICTIF). La rampe n'est ouverte ou fermée qu'à la fin du mouvement.
- R4. La commande de la rampe est une intention d'un personnage **à bord, dans le lieu de la rampe**. Aucune intention ne la commande depuis l'extérieur ni depuis le Datapad (référentiel B5.2).
- R5. Une demande de départ avec la rampe ouverte déclenche sa fermeture ; le départ n'a lieu qu'à la fermeture effective.
- R6. Personnage bloqué à l'extérieur : un vaisseau ne décolle pas tant qu'une rampe est ouverte (R5) ; il est donc impossible de partir en laissant un personnage à l'extérieur *sans le vouloir* si la rampe n'a pas été fermée par quelqu'un à bord. Aucun équipier ne ferme la rampe sur un personnage laissé dehors (arbitrage Q1).

### 3.3 Emplacements de la soute

- R7. Une soute a des emplacements fixes numérotés de 1 à `container_slots`. Un emplacement est : **libre**, **réservé** (par une tâche), **occupé verrouillé**, **occupé déverrouillé**.
- R8. Un emplacement n'a qu'un conteneur ; un conteneur n'a qu'un emplacement ou aucun. Le passage d'un conteneur de la zone de dépôt à une soute est le fait existant `cargo.container.loaded`, enrichi du numéro d'emplacement.
- R9. L'accrochage final (le conteneur est « à proximité d'un emplacement valide ») est une décision du client ; le noyau reçoit l'intention « poser le conteneur sur l'emplacement n » et la valide : emplacement libre ou réservé par cette tâche, conteneur au pouvoir de la tâche.

### 3.4 Arrimage

- R10. Le **verrouillage** suit la pose correcte, sans intention : le noyau émet le fait de verrouillage au tick suivant la pose, sauf si le conteneur a été volontairement déverrouillé pendant une tâche en cours (R11).
- R11. Le **déverrouillage** est une intention (bouton du conteneur, ou MFD cargo en B6). Il pose un drapeau « déverrouillé volontairement » qui dure jusqu'à la fin ou l'annulation de la tâche de manutention en cours sur ce conteneur ; tant qu'il dure, le verrouillage automatique ne se déclenche pas.
- R12. L'état de verrouillage du fait est l'état réel ; l'indicateur rouge/vert du client le lit tel quel.

### 3.5 Tâches de manutention

- R13. Une tâche de manutention porte : un acteur (joueur ou équipier), un exosquelette, un conteneur, un sens (chargement ou déchargement), un emplacement réservé (une tâche en file derrière une autre du même acteur ne réserve rien : son emplacement est choisi à la pose). Elle naît d'une intention du joueur (directe ou ordre à un équipier, par le mécanisme de `ordres-a-l-equipage.md`, le même pour l'intercom, le Datapad et le MFD).
- R14. Exclusions : un exosquelette, un conteneur et un emplacement ne sont tenus que par une tâche à la fois. Toute intention qui violerait cela est refusée avec un code (`handling_equipment_busy`, `handling_container_busy`, `handling_slot_busy`).
- R15. Ordres groupés : « charger tous les conteneurs disponibles » et « décharger tous » créent autant de tâches que de conteneurs, exécutées l'une après l'autre par le même acteur (« une équipe, une file », comme B4).
- R16. Durée logique d'une tâche : valeur de catalogue (provisoire, CHOIX FICTIF), quand le joueur ne regarde pas. Quand il regarde, la fin est signalée par le client (intention de fin) ; elle ne peut pas précéder un minimum fixé par la même valeur.
- R17. **Annulation** : intention du joueur. La tâche s'achève en « annulée » ; la réservation et l'exosquelette sont libérés ; le conteneur reste là où il est (zone de dépôt ou emplacement), jamais perdu, jamais dupliqué (invariant HM-I2).
- R18. Le **déchargement** est le chargement inversé : emplacement vers zone de dépôt, mêmes règles R13 à R17 ; il émet `cargo.container.unloaded` enrichi de l'emplacement libéré.
- R19. Un conteneur n'est livré (B7) qu'une fois déchargé sur la zone de dépôt de la destination.

### 3.6 Décollage non arrimé (A11)

- R20. Le décollage avec des conteneurs non verrouillés est autorisé (B5.7).
- R21. Au départ, chaque conteneur non verrouillé fait l'objet d'un **tirage de hasard à compteur** (racine, conteneur, tick du départ, type « arrimage »). Avec une probabilité tirée du catalogue (provisoire, CHOIX FICTIF), il subit un **dommage** : une fraction entière (en millièmes, valeur de catalogue, CHOIX FICTIF) de chacune de ses lignes est perdue.
- R22. La perte est un fait ; la quantité de la ligne baisse ; le bilan du bien reste nul : la quantité perdue est inscrite comme détruite (conservation testée). Une ligne dont la part de contrat est définie en est alors défaillante au sens de B3 si la quantité restante est inférieure à la quantité acceptée à la livraison.
- R23. Aucun dommage au vaisseau dans ce jalon (arbitrage Q2).

## 4. Intentions

| Intention | Qui | Refus principaux |
|---|---|---|
| `ramp.command` (ouvrir, fermer) | personnage à bord, dans le lieu de la rampe | `ramp_not_reachable`, `ramp_moving` |
| `handling.begin` (conteneur, sens, acteur) | joueur ; ordre à un équipier par `crew.order.give` | R14, `handling_no_exoskeleton`, `handling_ramp_closed` |
| `handling.place` (tâche, emplacement) | l'acteur de la tâche | `handling_slot_invalid` |
| `handling.complete` / `handling.cancel` (tâche) | l'acteur, ou le joueur pour cancel | `handling_task_unknown` |
| `container.unlock` (conteneur) | personnage à bord | `container_not_locked` |

## 5. Faits (versionnés, `x-emitters`, `x-kinds` dans chaque schéma)

`vessel.ramp.moved` (état de départ et d'arrivée), `handling.task.started`, `handling.task.completed`, `handling.task.cancelled`, `cargo.container.locked`, `cargo.container.unlocked`, `cargo.container.damaged` (conteneur, ligne, quantité perdue), `cargo.departure.requested` (départ différé à la fermeture de la rampe : vaisseau, destination, accélération), et l'enrichissement de `cargo.container.loaded` / `unloaded` (emplacement). Émetteur : le moteur du monde sur validation d'intention ; jamais un acteur.

## 6. Invariants

- HM-I1. Un exosquelette, un conteneur, un emplacement : au plus une tâche en cours.
- HM-I2. Tout conteneur est en exactement un lieu à tout tick ; l'annulation ne crée ni ne détruit de marchandise.
- HM-I3. La quantité d'un bien se conserve, la perte du R22 étant inscrite comme détruite.
- HM-I4. La rampe n'est jamais fermée ou ouverte avant la fin de son mouvement ; un départ n'a pas lieu rampe non fermée.
- HM-I5. L'état de verrouillage lu par le client est l'état du fait.

## 7. Tests

| Id | Exigence | Test | Genre |
|---|---|---|---|
| HM-T01 | R3, R4, R5 | Une commande de rampe hors du lieu est refusée ; le départ ferme la rampe et attend la fin du mouvement. | acceptation, négatif |
| HM-T02 | R7 à R10 | Un chargement pose, réserve puis verrouille ; l'état de l'emplacement suit. | acceptation |
| HM-T03 | R11 | Un conteneur déverrouillé volontairement pendant une tâche ne se reverrouille pas avant la fin de la tâche. | acceptation |
| HM-T04 | R14 | Chaque code d'exclusion est obtenu. | négatif |
| HM-T05 | R15 | « Charger tous » crée une file de tâches exécutée dans l'ordre. | acceptation |
| HM-T06 | R17 | Une annulation à chaque étape laisse le conteneur à un seul lieu. | propriété |
| HM-T07 | R18, R19 | Déchargement : mêmes règles, conteneur sur la zone de dépôt de destination. | acceptation |
| HM-T08 | R20 à R22 | Départ non arrimé : tirage reproductible (même racine, même résultat) ; la perte est conservative. | reproductibilité, propriété |
| HM-T09 | HM-I2, HM-I3 | Sur des suites aléatoires d'ordres et d'annulations, bilans nuls et un lieu par conteneur. | propriété |
| HM-T10 | R13 à R18 | Rejeu complet et rejeu depuis un instantané donnent le même état de manutention. | métamorphique |
| HM-T11 | R1 à R2 | Aucun nom de modèle d'exosquelette dans le noyau (garde du catalogue). | négatif |
| HM-T12 | HM-I5 | Le client montre autant d'indicateurs que d'emplacements occupés, avec la bonne couleur. | client |

## 8. Ce que le noyau ne produit pas : les assets

Le référentiel (B5.13) exige des assets et animations définitifs à la clôture. Je ne dispose d'aucun outil de modélisation ou d'animation 3D. Je ferai des représentations provisoires en primitives Godot (boîtes, cylindres, tweens), marquées provisoires, et je ne les présenterai pas comme définitives. Pour les définitifs il faudra : exosquelette (modèle rigé, 4 animations : marche, prise, dépose, repos), rampe (modèle articulé, animation d'ouverture et de fermeture), indicateur de verrou, conteneur (modèle avec bouton), au format glTF 2.0, échelle en mètres, dans `client/assets/`, une intervention humaine ou un outil externe.

## 9. Arbitrages

- Q1 (réponse de JF) : option (a). Personne n'est enfermé dehors : la rampe ne se ferme que sur commande à bord (R6).
- Q2 (réponse de JF) : marchandise seulement. Le dommage au vaisseau reste à faire ; R23 est sans objet dans ce jalon.
- Q3 (Claude, valeur de catalogue) : un exosquelette par vaisseau de départ qui a une soute ; le nombre vient des installations.
- Q4 (Claude) : une tâche menée hors de la présence du joueur suit la durée logique du R16, sans simulation physique.
