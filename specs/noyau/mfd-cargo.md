# Composant du noyau : MFD cargo et ordre de manutention par l'intercom (B6)

- Statut : validée par JF le 2026-12-11
- Date : 2026-12-11
- Code : client : page CARGO du MFD (`client/pilot/mfd/`), vue du bord ; noyau : `crates/kernel/src/crew_order.rs`, `crates/kernel/src/cargo/handling.rs`
- Porte visée : jalon Commerce, bloc B6 (`docs/decisions/2026-12-10-jalon-commerce.md`, ordre A9)
- Suppose : `specs/noyau/manutention-et-chargement.md` (B5), `specs/noyau/ordres-a-l-equipage.md` (3.10, intercom), `specs/noyau/mfd-pilote.md`
- Source des règles : référentiel du jalon Commerce (session du 2026-12-10), bloc B6 ; décisions A8 et A11 ; réponses de JF du 2026-12-11 (MFD en lecture seule ; intercom pour ordonner la manutention)

## 1. Objet

Deux interfaces de la manutention (B5) :

1. une page **CARGO** du MFD qui montre l'état de la soute au pilote ;
2. un **ordre de manutention** donné à un équipier par l'intercom du bord.

Aucune des deux ne crée de règle : la page lit, l'ordre emprunte le mécanisme d'ordres existant. Le noyau garde seul l'état vrai.

Exemple : le Polo est à quai, la rampe ouverte, deux caisses attendent sur la zone de dépôt. Depuis la passerelle, le commandant lit sur la page CARGO : emplacement 1 occupé verrouillé, 2 libre, 3 réservé ; rampe ouverte ; une tâche en cours. Il décroche l'intercom et ordonne à la soignante de charger les caisses ; elle va les chercher et les arrime.

## 2. Périmètre

Dans le périmètre : contenu et rafraîchissement de la page CARGO ; ordre « charger » ou « décharger » donné à un équipier, par intercom ou en face ; refus et comptes rendus.

Hors périmètre : toute commande depuis le MFD (rampe, déverrouillage, annulation restent dans la vue du bord, B5 R4 et R11) ; notification et Datapad (B8) ; l'ordre structuré à étapes conditionnelles (A11 complet) ; modèles, sons, animations.

## 3. Règles

### 3.1 Page CARGO (lecture seule)

- R1. La page CARGO s'ajoute aux pages du MFD de la passerelle et à celui d'un module de soute (décision de JF du 2026-12-11). Elle ne porte **aucune touche de commande** : ses touches ne servent qu'à changer de page ou de sous-page, à choisir un emplacement et à régler la luminosité (`mfd-pilote.md`, 3.2).
- R2. La page est un **simple afficheur**, sans graphisme de soute : la sous-page EMPLACEMENTS donne une ligne par emplacement, la sous-page ÉTIQUETTE la fiche de l'emplacement choisi, composée comme l'**étiquette de colis** des transporteurs (décision de JF du 2026-12-11). Chaque fiche porte : le numéro d'emplacement et son état (libre, réservé, occupé verrouillé, occupé déverrouillé) ; pour un conteneur occupant, l'étiquette : numéro de contrat, expéditeur, destination, bien et quantité, échéance (jour et heure du monde), identifiant du conteneur. Un champ que la vue ne donne pas est omis, jamais inventé. Dans la vue de bord, la même étiquette est un **écran simple en lecture seule** qui s'affiche à proximité d'un conteneur : numéro de contrat, expéditeur, destination, bien et quantité, sans échéance ni identifiant (demande de JF du 2026-12-12) ; en vol, aucune touche ne prend le conteneur en main, et le conteneur porté n'est plus dessiné sur son emplacement. Tout cela est géré par le client, le serveur n'envoie rien de plus. En en-tête, une ligne : état de la rampe et nombre de conteneurs sur la zone de dépôt ; en pied, les tâches de manutention en cours en une ligne chacune (acteur, sens, conteneur).
- R3. Elle lit la même vue de bord que la vue du bord (champs `cargo`, `drop_zone`, `handling`, `ramp`) : un fait, une source. Aucune donnée n'est copiée dans un second état.
- R4. Elle n'affiche que ce que croit le personnage (A15) : hors de la soute et sans capteur, la page montre les valeurs de la dernière lecture, datée. Une valeur absente s'affiche comme absente, jamais comme zéro.
- R5. Les libellés viennent des textes du client (A12) ; le nombre de lignes suit le nombre d'emplacements de la vue, jamais une constante.

### 3.2 Ordre de manutention à un équipier

- R6. L'ordre « charger » ou « décharger » est une intention `crew.order.give` d'un nouveau genre `handle` : `{ "member": n, "kind": "handle", "direction": "load" | "unload", "container": <conteneur> | "all", "intercom": <booléen> }`. L'intercom lève la condition de même pièce, comme pour les autres ordres (`ordres-a-l-equipage.md`, 3.10).
- R7. L'acceptation ne vérifie que les conditions ordinaires d'un ordre (équipier éveillé, ordonnateur à bord). L'équipier se déplace et **tente** l'ordre : les conditions de `handling.begin` de B5 (exosquelette libre, conteneur au bon endroit, conteneur et emplacement libres ; la rampe est hors du noyau, B5 R3) ne sont jugées qu'à sa tentative, avec ses propres croyances. Un refus donne le code de B5 (`cargo_unknown_container`, `cargo_not_on_drop_zone`, `handling_equipment_busy`, `handling_container_busy`, `handling_slot_busy`, `handling_no_exoskeleton`) ; l'équipier retourne alors vers le commandant et rend compte (R10). Décision de JF du 2026-12-11.
- R8. `"all"` suit R15 de B5 : autant de tâches que de conteneurs disponibles, exécutées l'une après l'autre par le même équipier.
- R9. L'exécutant est l'équipier, l'ordonnateur est le commandant (A11) : les faits de tâche portent les deux. La tâche suit ensuite B5 sans exception (réservation, pose, verrouillage automatique, durée logique, annulation).
- R10. Fin d'ordre : `crew.order.ended` avec le résultat (`done`, `refused`, `cancelled`) ; le compte rendu de l'équipier passe par le canal ordinaire des comptes rendus, avec délai. Le joueur n'est pas informé autrement : la page CARGO et la vue du bord montrent l'effet quand il a lieu.
- R11. Le déverrouillage reste hors d'un ordre : un équipier ne déverrouille que sur intention du joueur (B5 R11).

## 4. Intentions

| Intention | Qui | Refus principaux |
|---|---|---|
| `crew.order.give` (kind `handle`) | commandant à bord ; intercom pour l'ordre à distance | refus de 3.3 de `ordres-a-l-equipage.md` ; codes de B5 (R7) |

La page CARGO n'émet aucune intention.

## 5. Faits

Aucun nouveau type de fait de manutention. `crew.order.accepted` et `crew.order.ended` gagnent le genre `handle` (schéma versionné : le champ `kind` accepte la nouvelle valeur, ajout de `direction` et `container`, `x-emitters` et `x-kinds` inchangés).

## 6. Invariants

- **MC-I1.** La page CARGO ne modifie aucun état : aucun message du client vers le serveur n'en provient.
- **MC-I2.** Pour chaque emplacement, la page et le fait de B5 sont d'accord à tout instant où la vue est à jour.
- **MC-I3.** Une tâche confiée à un équipier ne réserve jamais un emplacement ou un exosquelette déjà tenu (B5 HM-I2).
- **MC-I4.** Rejeu complet et rejeu depuis un instantané donnent le même état de manutention, ordres de ce genre compris.

## 7. Tests

| Id | Exigence | Test | Genre |
|---|---|---|---|
| MC-T01 | R1, R3 | Les touches de la page CARGO n'émettent aucune intention ; une capture de messages le prouve. | client, négatif |
| MC-T02 | R2, R5 | La page montre autant de fiches que d'emplacements de la vue, avec le bon état et l'étiquette (contrat, expéditeur, destination, bien, quantité, échéance) ; un champ absent est omis. | client |
| MC-T03 | R4 | Hors lecture, la page affiche la dernière valeur datée, et « inconnu » pour une valeur absente. | client |
| MC-T04 | R6, R7 | Un ordre `handle` par l'intercom à un équipier d'une autre pièce est accepté ; un refus de B5 (déchargement d'un conteneur resté sur la zone de dépôt) est obtenu avec son code. | acceptation, négatif |
| MC-T05 | R8, R9 | « Tout charger » crée une file de tâches ; chaque fait porte l'équipier et le commandant. | acceptation |
| MC-T06 | R10 | Un ordre annulé par `release` laisse le conteneur à un seul lieu et écrit `crew.order.ended`. | propriété |
| MC-T07 | MC-I4 | Rejeu et rejeu depuis instantané : même état avec des ordres `handle`. | métamorphique |
| MC-T08 | R6 | Même racine de hasard, mêmes ordres : mêmes faits (reproductibilité). | reproductibilité |

## 8. Ce que le noyau ne produit pas

Aucun texte, aucun son, aucune animation : la page, ses libellés et l'annonce de l'intercom sont du client (A12).

## 9. Questions ouvertes (à trancher par JF)

Aucune. Tranchées par JF le 2026-12-11 : `handle` est une nouvelle valeur de `kind` en v1 (ajout dans `ordres-a-l-equipage.md`, 3.2) ; refus à la tentative de l'équipier (R7) ; page CARGO aussi sur le MFD d'un module de soute (R1).
