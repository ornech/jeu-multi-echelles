# Composant : paroles de l'équipage (étiquette civile structurée)

- Statut : validée par JF le 2026-12-05 (questions fermées : étiquette civile structurée ; paroles déduites, non des faits ; compte rendu entendu sur place seulement)
- Date : 2026-12-05
- Porte visée : G3 (étape « le monde vivant, vu par le joueur »)
- Décisions servies : `docs/decisions/2026-12-05-vie-de-l-equipage.md` (VE6, VE7, proposée) ; `docs/decisions/2026-11-20-internationalisation.md` (A12, acceptée : aucune chaîne affichable dans le noyau ni le serveur)
- Suppose : `specs/noyau/routine-de-l-equipage.md`, `specs/noyau/ordres-a-l-equipage.md`, `specs/noyau/bord-du-vaisseau.md` (message `aboard`)
- Source des règles : aucune ; DÉCISION DE CONCEPTION provisoire

## 1. Objet

Les équipiers parlent selon une étiquette civile. Le monde choisit qui dit quoi à qui, sous forme de clé de phrase. Le client traduit la clé et l'affiche dans une bulle.

Exemple : à 08 h 00, la soignante arrive à la passerelle pour sa veille. Le navigateur lui dit « Rien à signaler, Iris. À toi la veille. », puis part. Le commandant entre ensuite à la passerelle. Comme c'est leur premier contact depuis son réveil, Iris lui dit « Bonjour, Commandant. ». Quand il revient une heure plus tard, elle lui fait un signe de tête.

Hors périmètre :
- le texte libre et l'arbitre (`docs/experience-joueur.md`, 3.6) ;
- le mensonge et les croyances fausses ;
- le moral et la loyauté qui colorent le ton ;
- les comptes rendus à distance (intercom, messages).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| étiquette civile structurée | VE6 |
| le monde choisit, le client affiche | VE7 |
| clés seulement, traduction dans le client | A12 |
| « rien à signaler » seulement si c'est vrai pour l'équipier | VE6 ; réponse de JF du 2026-12-04 |

## 3. Comportement

### 3.1 Données

**`parole.json`** : une ligne par clé, avec l'occasion et le nombre de variantes. Statut : DÉCISION DE CONCEPTION, provisoire ; `remplace_par` : paroles selon le moral, la loyauté et le gradient d'autorité. Le texte de chaque variante est dans `client/locale/` (msgid anglais, traduction française).

| Clé | Occasion | Paramètres |
| --- | --- | --- |
| `greet_commander` | premier contact du jour avec le commandant | aucun |
| `greet_peer` | premier contact du jour entre pairs | `name` |
| `nod` | contact suivant, ou interlocuteur qui mange (geste, sans texte) | aucun |
| `handover_quiet` | relève sans événement à signaler | `name` |
| `handover_events` | relève avec événements | `name`, `count` |
| `order_ack` | ordre accepté (répété avant exécution) | `kind`, `room` |
| `order_report` | ordre terminé (`done`) | `kind`, `room` |
| `order_released` | libéré d'un ordre `follow` | aucun |

**`convention_de_parole.json`** :

| Champ | Valeur | Statut |
| --- | --- | --- |
| `evenements_a_signaler` | `vessel.departure.occurred`, `vessel.flight.arrived`, `vessel.docking.completed`, `vessel.distress.declared`, `vessel.engine.cut`, `vessel.flight.exhausted` | DÉCISION DE CONCEPTION, provisoire ; `remplace_par` : ce que l'équipier a perçu et croit (modèle des croyances) |
| `activites_muettes` | `sleep` | DÉCISION DE CONCEPTION |
| `activites_sans_salutation` | `meal` | DÉCISION DE CONCEPTION |

### 3.2 Occasions

1. **Rencontre.** Au tick où deux personnes du même vaisseau se retrouvent dans la même pièce (l'une y arrive, ou l'autre y était déjà), chacune salue l'autre une fois.
   - Le premier contact depuis la fin de son dernier sommeil, l'équipier dit `greet_commander` au commandant, `greet_peer` à un pair.
   - Ensuite, ou si l'interlocuteur a une activité de `activites_sans_salutation`, il fait `nod`.
   - Rien n'est dit si l'un des deux a une activité de `activites_muettes`.
2. **Relève.** Le veilleur sortant parle au tick où le veilleur entrant arrive à la passerelle (`routine-de-l-equipage.md`, 3.5). Il dit `handover_events` s'il est arrivé au vaisseau, pendant sa veille, au moins un fait de `evenements_a_signaler`, sinon `handover_quiet`.
3. **Ordre.** `crew.order.accepted` fait dire `order_ack` à l'équipier, adressé à l'ordonnateur. `crew.order.ended` avec `done` fait dire `order_report` dans la pièce où l'ordre s'achève, adressé à l'ordonnateur ; avec `released`, `order_released`.

Adresse : au commandant, la phrase le nomme par son titre ; à un pair, par son prénom. Le prénom est le premier mot du nom du personnage, tant que les données n'ont pas de champ prénom (simplification).

### 3.3 Variante

Si une clé a plusieurs variantes, le choix est tiré au hasard à compteur, avec ce contexte : racine de hasard, locuteur, tick, type de tirage `utterance`. C'est le même choix à chaque rejeu.

### 3.4 Calcul et envoi

Les paroles ne sont pas des faits : elles se déduisent des faits, de la routine et de la présence. Les ordres et leurs fins sont déjà des faits (`ordres-a-l-equipage.md`). Le serveur les calcule en construisant le message `aboard` d'une session, et seulement pour la pièce où se tient le personnage de la session. Il ajoute au message :

```json
"speech": [{"from": 3, "to": "me", "key": "greet_commander", "variant": 1, "params": {}},
           {"from": 2, "to": 4, "key": "handover_quiet", "variant": 2, "params": {"name": "Iris"}}]
```

- `from` et `to` sont des numéros d'équipier ; `"me"` désigne le personnage de la session.
- `params.room` et `params.kind` sont des identifiants de pièce et d'ordre, traduits par le client.
- Aucun identifiant d'entité n'apparaît (BV-I4).

La mémoire des rencontres (qui a déjà salué qui depuis son réveil) est tenue par le serveur, par vaisseau où se tient un joueur. Elle n'est ni un fait ni un état du monde. Si le serveur redémarre, elle est perdue, et un équipier peut saluer deux fois (choix technique, 8).

### 3.5 Client

Le client affiche chaque parole reçue dans une bulle au-dessus du locuteur. Il traduit la clé et la variante par `client/locale/`, et `nod` par un geste. Il n'invente aucune phrase : les phrases en dur du prototype (`tools/deck/crew.gd`) ne sont pas reprises.

## 4. Invariants

- **PL-I1.** Ni le noyau ni le serveur n'envoient de texte : seulement des clés, des numéros et des identifiants de pièce.
- **PL-I2.** `handover_quiet` n'est dit que si aucun fait de `evenements_a_signaler` n'a touché le vaisseau pendant la veille du locuteur.
- **PL-I3.** Personne ne parle à un équipier dont l'activité est muette, ni ne le fait parler.
- **PL-I4.** La même avance du monde donne les mêmes paroles, variantes comprises.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| PL-T01 | 3.2 (1) | Un commandant de test entre dans la pièce d'un équipier éveillé : la session reçoit `greet_commander` ; il ressort et revient : `nod`. | exemple |
| PL-T02 | 3.2 (1), PL-I3 | Dans la pièce d'un équipier qui dort, rien n'est dit ; d'un équipier qui mange, `nod`. | négatif |
| PL-T03 | 3.2 (2), PL-I2 | À la relève, sans fait signalable : `handover_quiet` ; avec un départ du vaisseau pendant la veille : `handover_events` avec `count` égal à 1. | exemple |
| PL-T04 | 3.2 (3) | Un ordre accepté fait dire `order_ack` ; sa fin `done`, `order_report` dans la pièce où il s'achève. | exemple |
| PL-T05 | 3.4 | Une session ne reçoit que les paroles de la pièce où se tient son personnage. | négatif |
| PL-T06 | PL-I1 | Les messages `aboard` d'un jour avancé ne contiennent que des clés de `parole.json`, des numéros et des identifiants de pièce ; aucune chaîne affichable n'est dans `crates/`. | propriété |
| PL-T07 | 3.3, PL-I4 | Deux serveurs sur la même racine, avancés pareillement, envoient les mêmes paroles et les mêmes variantes. | métamorphique |
| PL-T08 | 3.5 | Toute clé de `parole.json` et chaque variante ont une traduction dans `client/locale/fr.po`. | propriété |

## 6. Cas limites

- Deux personnes entrent dans la même pièce au même tick : chacune salue l'autre, dans l'ordre des numéros d'équipier.
- Une veille vacante (veilleur sous un ordre) : pas de relève, donc pas de compte rendu.
- Le commandant n'est pas là à la fin d'un ordre : il n'entend pas le compte rendu (simplification ; remplacée par les canaux d'information, A11).

## 7. Simplifications

| Simplification | Phénomène qui la remplacera |
| --- | --- |
| Événements à signaler : une liste de types de faits | ce que l'équipier a perçu et croit |
| Prénom = premier mot du nom | champ prénom dans les données |
| Compte rendu dit sur place seulement | compte rendu par intercom ou message, avec délais |

## 8. Choix techniques (tranchés par Claude, signalés)

- Paroles déduites plutôt que faits : aucune n'a de conséquence sur le monde en v1 ; un fait par salutation ferait grossir le FactLog sans rien apporter.
- Mémoire des rencontres dans le serveur : c'est une donnée de perception, non une vérité du monde.
- Données (2026-12-05) : `parole.json` (colonnes `occasion`, `variantes`) et trois listes en tables séparées, comme `activite_sans_ordre` : `evenement_a_signaler.json`, `activite_muette.json`, `activite_sans_salutation.json` ; elles n'ont pas de fichier `convention_de_parole.json`. Le monde les transmet au noyau par `crew.speech.defined` v1.
- Calcul (2026-12-05) : `Kernel::speech(vessel, tick, facts, memory)`. Le noyau ne relit jamais son FactLog (EM-T05) : le serveur lui passe les faits. Les faits d'ordre sont suivis par position, pour qu'un ordre accepté au tick déjà entendu ne soit pas perdu. Les listes de paroles nomment des activités de la journée type ; un équipier sous un ordre n'en a aucune pour elles.

## 9. Questions ouvertes

Aucune.

## 10. Sources

Composant sans source de règle.
