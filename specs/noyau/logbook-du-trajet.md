# Composant du noyau : Logbook du trajet

- Statut : validée par JF le 2026-12-18 (quatre faits consignés : départ, saut, émergence, arrivée ; détail délégué)
- Date : 2026-12-18
- Code : `crates/kernel/src/kernel.rs` (réaction du robot), `crates/kernel/src/protocol.rs` (source de paramètre) ; données : `data/catalogue/regle_de_consignation.json`, `data/catalogue/parametre_de_message.json`
- Suppose : `docs/decisions/2026-11-22-consignation-reactive-du-robot.md`, `specs/noyau/saut-et-emergence.md`, `specs/noyau/mfd-prog.md`
- Source des règles : réponse de JF du 2026-12-18 (« Oui, ces quatre faits »)

## 1. Objet

Le robot du vaisseau tient le Logbook selon le protocole de sa version de modèle (décision de consignation réactive). Jusqu'ici, sa réaction n'existait qu'en support de test, sur un fait que la production n'émet pas (`vessel.departure.occurred`). Le trajet laissait donc le Logbook vide.

Cette spécification branche la réaction en production et donne au protocole de `valdrik_m1_v1` les quatre événements du trajet. PROG et le Datapad les affichent ensuite.

## 2. Périmètre

Inclus : réaction du robot à tout fait déclaré du monde qui nomme un vaisseau, nouvelle source de paramètre, protocole du trajet.
Exclus : traduction des identifiants d'astre en noms dans le Logbook (affichage client), clairance de départ (reportée, `specs/noyau/mfd-prog.md`, section 6).

## 3. Règles

**LT-1 — Quand le robot réagit.** Après qu'un fait déclaré est enregistré et que les règles lui sont appliquées, que ce fait vienne d'une intention validée ou du moteur du monde, le noyau cherche le vaisseau qu'il nomme : le champ `vessel_id`. Sans ce champ, aucune réaction.

**LT-2 — Ce que le robot consigne.** Si le vaisseau a un robot qui le sert et un Logbook, et si le protocole de la version installée sur ce robot a une ligne pour le type du fait, le robot écrit une entrée `logbook.entry.recorded` en forme robot : catégorie et identifiant de message de la ligne, paramètres selon leurs sources. L'entrée a pour auteur le robot et pour cause le fait consigné. Elle est écrite au tick du fait.

**LT-3 — Source « champ du fait ».** Une source de paramètre nouvelle, `payload`, prend la valeur du champ entier du fait qui porte le nom du paramètre, écrite en décimal. Un champ absent ne donne pas d'entrée (ligne de protocole inapplicable à ce fait). Les sources `base` et `tick` restent.

**LT-4 — Entrée invalide.** Une entrée que le validateur des entrées refuse (catégorie inconnue, par exemple) n'est pas écrite. Le monde continue : un défaut du protocole ne bloque ni le vol ni l'intention qui l'a causé.

**LT-5 — Pas de réaction en chaîne.** L'entrée du robot n'est pas un fait déclaré : elle ne déclenche aucune réaction.

## 4. Protocole de `valdrik_m1_v1`

Catégorie : `navigation` (catalogue existant). Statut : DÉCISION DE CONCEPTION.

| Événement | Type de fait | Message | Paramètres |
|---|---|---|---|
| Départ | `vessel.destination.programmed` | `trajet.depart` | `destination`, `tick` |
| Départ en saut | `vessel.clearance.programmed` | `trajet.depart` | `destination`, `tick` |
| Saut | `vessel.jump.started` | `trajet.saut` | `destination`, `tick` |
| Émergence | `vessel.jump.emerged` | `trajet.emergence` | `station`, `tick` |
| Arrivée | `vessel.docking.completed` | `trajet.arrivee` | `station`, `tick` |

L'arrivée est l'amarrage, pas la fin du vol (`vessel.flight.arrived`) : pour l'équipage, le trajet finit à quai. La ligne `decollage` existante reste.

## 5. Critères d'acceptation

- LT-A1 : un départ ordonné par intention donne une entrée `trajet.depart` du robot, causée par le fait de destination programmée.
- LT-A2 : un saut, son émergence et l'amarrage qui suit donnent chacun leur entrée, dans cet ordre.
- LT-A3 : un fait déclaré hors protocole ne donne aucune entrée.
- LT-A4 : même racine et mêmes intentions, mêmes entrées (reproductibilité).
