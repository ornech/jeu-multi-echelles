# Composant : Datapad (appareil personnel du personnage)

- Statut : validée par JF le 2026-12-12
- Date : 2026-12-11
- Code : client : Datapad ; noyau : seulement la portée du réseau (3.2) et des requêtes de lecture existantes
- Porte visée : après le jalon Commerce ; B8 (`specs/noyau/datapad-et-notifications.md`) en est le premier contenu
- Suppose : `specs/noyau/datapad-et-notifications.md` (B8), `specs/noyau/reception-et-paiement.md` (B7), `specs/noyau/ordres-a-l-equipage.md`, `specs/noyau/liaison-de-donnees-et-transpondeur.md` (lue seulement), `docs/glossaire.md` (Logbook)
- Source des règles : réponses de JF du 2026-12-11 (pages retenues, portée du réseau, indicateur de débit, spécification séparée)

## 1. Objet

Le Datapad est l'appareil que le personnage porte. Il réunit, en pages, ce que le personnage sait et peut consulter : contrats, historique, messages, Logbook, crédits, canal de communication. Il ne crée aucune règle de jeu : il lit ce que le serveur lui a envoyé (A15) et n'émet que des intentions existantes.

Exemple : le commandant est sur Mars, au sol. Le réseau planétaire porte son Datapad : il reçoit le compte rendu d'une équipière et lit son solde. Il décolle ; en orbite, entre deux mondes, le Datapad perd le réseau : l'indicateur de débit tombe à zéro, les pages gardent leur dernière lecture, datée.

## 2. Périmètre

Dans le périmètre : pages du Datapad ; portée du réseau ; indicateur de débit ; lecture hors réseau.

Hors périmètre : contenu des pages Logbook, finances et messages (ils lisent des faits existants) ; liaison de données et transpondeur du MFD (spécification de l'autre chantier, non modifiée) ; modèles, sons, habillage.

## 3. Règles

### 3.1 Pages

- R1. Le Datapad a six pages : **Contrats** (B8), **Historique**, **Messages**, **Logbook**, **Crédits**, **Canal**. L'ordre et les libellés viennent des données du client (A12). Le Datapad est un terminal portatif que le personnage porte en permanence : il s'ouvre et se range à tout moment (Tab, Échap), à la manière des autres terminaux (cadre, écran sombre, barre d'état avec réseau et débit), jamais comme une fenêtre ordinaire ; il s'affiche **centré sur l'écran**. Les pages se choisissent par des **boutons physiques de part et d'autre de l'écran**, comme sur les MFD (la page affichée est allumée), jamais par des liens cliquables. Un bouton ne porte **aucun texte, seulement une flèche** tournée vers l'écran (`>` à gauche, `<` à droite) ; le nom de la page qu'il affiche est écrit **sur l'écran, en face de la flèche**, du côté du bouton.
- R1b. **Contrats** : un contrat accepté et en cours s'affiche avec le bien, la provenance (station où l'offre a été publiée), la destination, le nombre d'unités prévues (pour un contrat de conteneurs : le nombre de conteneurs prévus) et le nombre reçu, l'échéance, le paiement et l'état. Tant que la première lecture n'est pas arrivée, la page dit « lecture en cours » ; une lecture refusée en donne la raison ; « aucun contrat accepté » ne s'affiche qu'après une lecture reçue sans contrat.
- R1c. **Historique** : les contrats terminés (clos, expirés, échoués, saisis), le plus récent en premier, avec les mêmes données que la page Contrats.
- R2. **Messages** : messages reçus par le personnage (comptes rendus des équipiers, avis de stations, courriers), avec leur date de réception. Un message absent n'apparaît pas : le Datapad ne montre jamais ce qui n'est pas parvenu (A15).
- R3. **Logbook** : lecture des entrées du Logbook dont le personnage détient les droits ; refus de lecture sinon (`logbook.reader_not_rights_holder`). Lecture seule ; l'écriture reste l'intention `logbook.entry.add` du Logbook, non reprise ici.
- R4. **Crédits** (anciennement Finances) : solde du compte personnel, factures émises et payées, dépôts versés ou rendus, en entiers. Chaque ligne cite le fait qui la porte ; aucun total n'est recalculé par le client. Le solde vient de la vue du solde (`specs/noyau/vue-du-solde.md`) ; tant qu'elle n'a jamais été lue, la page affiche « Solde : non lu » (une valeur jamais lue est absente, jamais zéro) et, par contrat, le paiement prévu avec son état (à recevoir, perçu, perdu).
- R5. **Canal** : état du réseau, indicateur de débit, et rien d'autre en B8 (3.2 et 3.3).
- R6. Le Datapad n'émet que des intentions existantes : clôture partielle (B8). Il n'accepte aucun contrat hors comptoir (comptoir R5).

### 3.2 Portée du réseau

- R7. Le réseau du Datapad est limité au **lieu où se trouve le personnage** : la planète (ou la lune) où il est, ou le vaisseau où il est à bord. Il ne porte aucun message vers ou depuis un autre corps.
- R7 bis. Vaisseau amarré : le personnage à bord a le réseau du vaisseau **et** celui du lieu d'amarrage.
- R8. Hors de tout corps et de tout vaisseau, dans l'espace, le Datapad n'a **aucun réseau**. Un vaisseau lui-même fournit le réseau à son bord, y compris en vol : le personnage à bord garde le réseau du vaisseau, mais pas celui d'une planète.
- R9. Le réseau d'un lieu n'est pas celui de la liaison de données du MFD : le Datapad ne contacte pas une cible détectée en vol.
- R10. Sans réseau, rien n'est reçu ni envoyé ; ce qui était en route arrive à la reconnexion, avec le retard du canal d'information (délais des canaux d'information), jamais plus tôt.
- R11. Hors réseau, les pages gardent leur dernière lecture, affichée comme telle (datée) ; une valeur jamais lue s'affiche absente, pas zéro.

### 3.3 Indicateur de débit

- R12. L'indicateur de débit est **simulé par le client**, pour l'ambiance : il suit l'état du réseau (R7, R8) et module un débit d'affichage ; il ne sort d'aucun fait et n'a aucun effet sur le monde.
- R13. Le client ne tire aucun hasard dans le noyau : sa fluctuation est locale, non partagée, non rejouée.
- R14. L'indicateur ne montre jamais plus que l'état réel : réseau absent = débit nul, sans simulation.

## 4. Intentions

Aucune nouvelle. `delivery.contract.close_partial` (B8) ; `logbook.entry.add` n'est pas offerte au Datapad.

## 5. Faits

Aucun nouveau fait. L'état du réseau est une conséquence du lieu du personnage (R7, R8), lu dans la vue qu'il a reçue.

## 6. Invariants

- **DPD-I1.** Aucune page n'affiche une donnée que le personnage n'a pas reçue.
- **DPD-I2.** Sans réseau, aucune intention n'est émise par le Datapad.
- **DPD-I3.** L'indicateur de débit n'écrit rien dans le monde.

## 7. Tests

| Id | Exigence | Test | Genre |
|---|---|---|---|
| DPD-T01 | R7, R8 | Personnage au sol, à bord d'un vaisseau en vol, puis dans l'espace : réseau présent, présent, absent. | acceptation |
| DPD-T02 | R10, R11 | Sans réseau, les pages gardent leur dernière lecture datée ; à la reconnexion, les messages arrivent avec leur retard. | client |
| DPD-T03 | R2, DPD-I1 | Aucun message non reçu n'apparaît. | négatif |
| DPD-T04 | R3 | Lecture du Logbook sans les droits : refus avec le motif. | négatif |
| DPD-T05 | R4 | Un total de finances égale la somme des faits cités (conservation). | propriété |
| DPD-T06 | R12 à R14 | Débit nul sans réseau ; l'indicateur n'émet aucun message. | client |

## 8. Questions ouvertes

Aucune. Tranchées par JF le 2026-12-11 : « Canal » est la page du canal de communication ; en vol, le personnage à bord garde le réseau local du vaisseau seulement (R8) ; amarré, il a les deux réseaux, celui du vaisseau et celui du lieu d'amarrage (R7 bis).
