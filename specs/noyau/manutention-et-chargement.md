# Composant du noyau : manutention et chargement (B5)

- Statut : révisée le 2026-12-12 selon `docs/decisions/2026-12-12-manutention-geste-local-fait-unique.md` (acceptée) ; validée par JF le 2026-12-12 (version du 2026-12-11 remplacée)
- Date : 2026-12-11
- Code : `crates/kernel/src/handling.rs` (nouveau), `crates/kernel/src/cargo.rs`, `crates/kernel/src/flight.rs`, client : vue du bord, MFD cargo (B6)
- Porte visée : jalon Commerce, bloc B5 (`docs/decisions/2026-12-10-jalon-commerce.md`, ordre A9)
- Suppose : `specs/noyau/conteneurs.md` (B4), `specs/noyau/cargaison.md`, `specs/noyau/ordres-a-l-equipage.md`
- Source des règles : référentiel du jalon Commerce (session du 2026-12-10), bloc B5 ; décisions A8 et A11

## 1. Objet

Un conteneur déposé sur le tarmac (B4) doit entrer dans la soute, y être arrimé, puis en sortir. Le **geste** (rampe, marche, prise, port, dépôt, position des caisses pendant le geste) appartient au client : il est immédiat et ne se négocie pas avec le serveur. Le noyau tient ce qui est un **fait du monde** : le contenu de chaque emplacement de la soute, l'arrimage, la livraison, les dommages. Il reçoit **une seule intention par caisse transférée** et la valide contre les faits du monde.

Seule exception : les ordres groupés donnés à un équipier (PNJ), qui demandent un temps de travail et gardent une tâche côté serveur (décision acceptée, question 2).

## 2. Périmètre

Dans le périmètre : exosquelette comme équipement ; emplacements numérotés de la soute ; transfert d'une caisse entre zone de dépôt et emplacement ; verrouillage ; ordres groupés à un équipier ; déchargement ; décollage non arrimé et ses dommages.

Hors périmètre : rampe (état, mouvement, commande : client), marche, prise, guidage ; modèles 3D, animations, sons (voir section 8) ; contrôle à destination (B7) ; MFD cargo, intercom, Datapad (B6, B8) : ils n'émettent que des intentions de la section 4 ; masse de la cargaison en vol (A8, sans effet).

## 3. Règles

### 3.1 Exosquelette

- R1. L'exosquelette est un **modèle d'équipement** du catalogue (`data/catalogue/equipements/`), installé à bord d'un vaisseau. Le nombre d'exosquelettes d'un vaisseau est celui de ses installations de ce modèle ; il ne se code pas.
- R2. Pour un équipier, un exosquelette est **libre** ou **utilisé par** lui, le temps de sa tâche (R13). Pour le joueur, l'exosquelette est un attribut du geste (client) : le noyau ne le suit pas.

### 3.2 Rampe et départ

- R3. La rampe n'existe pas dans le noyau : son état, son mouvement et sa commande sont ceux du client. Le noyau ne la lit ni ne la refuse.
- R5. Le client ferme sa rampe avant de déclarer le départ ; l'intention de départ ne porte pas d'état de rampe.
- R6. Un personnage laissé à l'extérieur est une affaire du client : il ne ferme pas la rampe sur un personnage resté dehors ou dans le passage : l'encadrement de l'écoutille et la rampe, jamais la soute derrière elle, d'où on la commande. Dans un équipage de joueurs, le jeu de celui qui commande vérifie que le passage est libre ; les autres suivent sa commande et ne la contredisent jamais. La rampe est rentrée dès que le vaisseau quitte le quai. Aucun équipier ne ferme la rampe sur un personnage laissé dehors (arbitrage Q1).

### 3.3 Emplacements de la soute

- R7. Une soute a des emplacements fixes numérotés de 1 à `container_slots`. Un emplacement est : **libre**, **occupé verrouillé**, **occupé déverrouillé**. Il n'y a plus d'état « réservé » pour le joueur ; un équipier en tâche réserve l'emplacement (R13).
- R8. Un emplacement n'a qu'un conteneur ; un conteneur n'a qu'un emplacement ou aucun. Le passage d'un conteneur de la zone de dépôt à une soute est le fait existant `cargo.container.loaded`, enrichi du numéro d'emplacement.
- R9. L'accrochage final (le conteneur est « à proximité d'un emplacement valide ») est une décision du client ; le noyau reçoit l'intention de transfert « caisse X, de la zone de dépôt vers l'emplacement n » (ou l'inverse) et la valide contre les faits : caisse sur la zone de dépôt du vaisseau, emplacement libre (chargement) ou occupé par cette caisse (déchargement). Un refus est rare ; le client se recale alors sur la vue du serveur pour cette caisse.

### 3.4 Arrimage

- R10. Le **verrouillage** suit le transfert de chargement, sans intention : le noyau émet le fait de verrouillage au tick suivant, sauf si la caisse a été volontairement déverrouillée (R11).
- R11. Le **déverrouillage** est une intention (bouton du conteneur, ou MFD cargo en B6). Il pose un drapeau « déverrouillé volontairement » qui dure jusqu'au déchargement de cette caisse ; tant qu'il dure, le verrouillage automatique ne se déclenche pas.
- R12. L'état de verrouillage du fait est l'état réel ; l'indicateur rouge/vert du client le lit tel quel.

### 3.5 Transfert et ordres groupés

- R13. **Tâche d'équipier** (seul cas de tâche serveur) : une tâche porte un équipier, un exosquelette, un conteneur, un sens et, pour un chargement, un emplacement réservé. Elle naît d'un ordre du joueur par le mécanisme de `ordres-a-l-equipage.md`. Ses exclusions (un exosquelette, un conteneur, un emplacement par tâche à la fois) sont refusées avec `handling_equipment_busy`, `handling_container_busy`, `handling_slot_busy`.
- R14. Un transfert du joueur (R9) est refusé si la caisse ou l'emplacement est tenu par la tâche d'un équipier (`handling_container_busy`, `handling_slot_busy`). Le joueur n'a ni tâche, ni durée, ni réservation.
- R15. Ordres groupés : « charger tous les conteneurs disponibles » et « décharger tous » donnent à l'équipier autant de tâches que de conteneurs, exécutées l'une après l'autre (« une équipe, une file », comme B4).
- R16. Durée d'une tâche d'équipier : valeur de catalogue (provisoire, CHOIX FICTIF). À son terme, le noyau émet le même transfert que R9.
- R17. **Annulation** d'une tâche d'équipier : intention du joueur ; la réservation et l'exosquelette sont libérés ; le conteneur reste où il est, jamais perdu, jamais dupliqué (HM-I2).
- R18. Le **déchargement** est le chargement inversé : emplacement vers zone de dépôt ; il émet `cargo.container.unloaded` enrichi de l'emplacement libéré.
- R19. Un conteneur n'est livré (B7) qu'une fois déchargé sur la zone de dépôt de la destination.

### 3.6 Décollage non arrimé (A11)

- R20. Le décollage avec des conteneurs non verrouillés est autorisé (B5.7).
- R21. Au départ, chaque conteneur non verrouillé fait l'objet d'un **tirage de hasard à compteur** (racine, conteneur, tick du départ, type « arrimage »). Avec une probabilité tirée du catalogue (provisoire, CHOIX FICTIF), il subit un **dommage** : une fraction entière (en millièmes, valeur de catalogue, CHOIX FICTIF) de chacune de ses lignes est perdue.
- R22. La perte est un fait ; la quantité de la ligne baisse ; le bilan du bien reste nul : la quantité perdue est inscrite comme détruite (conservation testée). Une ligne dont la part de contrat est définie en est alors défaillante au sens de B3 si la quantité restante est inférieure à la quantité acceptée à la livraison.
- R23. Aucun dommage au vaisseau dans ce jalon (arbitrage Q2).

## 4. Intentions

| Intention | Qui | Refus principaux |
|---|---|---|
| `handling.transfer` (caisse, sens, emplacement) | le joueur, à bord | `handling_container_busy`, `handling_slot_busy`, `handling_slot_invalid`, `handling_container_unknown` |
| `handling.begin` (conteneur, sens, équipier) | ordre à un équipier par `crew.order.give` | R13, `handling_no_exoskeleton` |
| `handling.cancel` (tâche) | le joueur | `handling_task_unknown` |
| `container.unlock` (conteneur) | personnage à bord | `container_not_locked` |

## 5. Faits (versionnés, `x-emitters`, `x-kinds` dans chaque schéma)

`handling.task.started`, `handling.task.completed`, `handling.task.cancelled` (tâches d'équipier seulement), `cargo.container.locked`, `cargo.container.unlocked`, `cargo.container.damaged` (conteneur, ligne, quantité perdue), `cargo.departure.requested` (vaisseau, destination, accélération ; sans attente de rampe), et l'enrichissement de `cargo.container.loaded` / `unloaded` (emplacement). Supprimé : `vessel.ramp.moved`. Émetteur : le moteur du monde sur validation d'intention ; jamais un acteur.

## 6. Invariants

- HM-I1. Un exosquelette, un conteneur, un emplacement : au plus une tâche d'équipier en cours.
- HM-I2. Tout conteneur est en exactement un lieu à tout tick ; l'annulation ne crée ni ne détruit de marchandise.
- HM-I3. La quantité d'un bien se conserve, la perte du R22 étant inscrite comme détruite.
- HM-I4. Un transfert du joueur ne laisse jamais une caisse sur deux emplacements ni sans lieu.
- HM-I5. L'état de verrouillage lu par le client est l'état du fait.

## 7. Tests

| Id | Exigence | Test | Genre |
|---|---|---|---|
| HM-T01 | R5 | Une intention de départ est acceptée sans état de rampe ; le départ n'attend aucun mouvement. | acceptation |
| HM-T02 | R7 à R10 | Un transfert de chargement occupe l'emplacement puis verrouille ; l'état de l'emplacement suit. | acceptation |
| HM-T03 | R11 | Un conteneur déverrouillé volontairement ne se reverrouille pas avant son déchargement. | acceptation |
| HM-T04 | R13, R14 | Chaque code d'exclusion est obtenu (équipier contre joueur, équipier contre équipier). | négatif |
| HM-T05 | R15 | « Charger tous » donne à l'équipier une file de tâches exécutée dans l'ordre. | acceptation |
| HM-T06 | R17 | Une annulation à chaque étape laisse le conteneur à un seul lieu. | propriété |
| HM-T07 | R18, R19 | Déchargement : mêmes règles, conteneur sur la zone de dépôt de destination. | acceptation |
| HM-T08 | R20 à R22 | Départ non arrimé : tirage reproductible (même racine, même résultat) ; la perte est conservative. | reproductibilité, propriété |
| HM-T09 | HM-I2, HM-I3 | Sur des suites aléatoires de transferts et d'annulations, bilans nuls et un lieu par conteneur. | propriété |
| HM-T10 | R13 à R18 | Rejeu complet et rejeu depuis un instantané donnent le même état de manutention. | métamorphique |
| HM-T11 | R1 à R2 | Aucun nom de modèle d'exosquelette dans le noyau (garde du catalogue). | négatif |
| HM-T12 | HM-I5 | Le client montre autant d'indicateurs que d'emplacements occupés, avec la bonne couleur. | client |
| HM-T13 | R3, R6 | Client : la rampe s'ouvre et se ferme localement, ne se ferme jamais sur le personnage placé dans le passage, se ferme depuis la soute, et aucun jeu de l'équipage ne la rouvre de lui-même. | client |

## 8. Ce que le noyau ne produit pas : les assets

Le référentiel (B5.13) exige des assets et animations définitifs à la clôture. Je ne dispose d'aucun outil de modélisation ou d'animation 3D. Je ferai des représentations provisoires en primitives Godot (boîtes, cylindres, tweens), marquées provisoires, et je ne les présenterai pas comme définitives. Pour les définitifs il faudra : exosquelette (modèle rigé, 4 animations : marche, prise, dépose, repos), rampe (modèle articulé, animation d'ouverture et de fermeture), indicateur de verrou, conteneur (modèle avec bouton), au format glTF 2.0, échelle en mètres, dans `client/assets/`, une intervention humaine ou un outil externe.

## 9. Arbitrages

- Q1 (réponse de JF) : option (a). Personne n'est enfermé dehors : la rampe ne se ferme que sur commande à bord (R6).
- Q2 (réponse de JF) : marchandise seulement. Le dommage au vaisseau reste à faire ; R23 est sans objet dans ce jalon.
- Q3 (Claude, valeur de catalogue) : un exosquelette par vaisseau de départ qui a une soute ; le nombre vient des installations.
- Q4 (Claude) : une tâche menée hors de la présence du joueur suit la durée logique du R16, sans simulation physique.
