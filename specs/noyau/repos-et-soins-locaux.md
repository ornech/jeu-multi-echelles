# Repos au dortoir et soins à la clinique

Présentation locale validée par JF le 2026-12-21, après essai jouable.

Le dortoir propose des lits réservés pendant le repos des passants. Les personnages rejoignent un lit accessible, s'allongent, puis reprennent leur déplacement. Les durées et emplacements sont des choix fictifs dans `client/data/dormitory.json`.

La clinique reste un seul lieu avec un sol uni clair. Une cloison sépare l'attente des soins ; son ouverture porte des bandes jaunes et noires jointives, de la même largeur que la cloison. Huit chaises, des plantes, quatre lits et leurs scopes composent le mobilier. Les têtes des lits et des patients sont dirigées vers les murs extérieurs.

Un passant réserve une chaise dès son entrée. Sans place disponible, il quitte le lieu. Un médecin vient le chercher et l'accompagne à un lit réservé. Le patient s'allonge, attend l'infirmier puis reçoit des soins pendant la durée configurée avant de repartir. Un seul médecin et un seul infirmier travaillent dans la clinique. Des étoiles animées identifient les patients malades.

Le joueur peut réserver une chaise disponible, signalée par l'indicateur d'interaction bleu, attendre son tour, suivre le médecin puis utiliser le lit réservé. Il peut se relever. Les points de vie rendus par le sommeil sont décrits dans `survie-du-personnage.md`. Rien de ceci n'entraîne de consommation de stock par ces personnages.

## Soins payants

Règle de la grille du commerce validée par JF le 22 décembre 2026.

- Un soin simple du joueur coûte 150 crédits (`data/lieux/port.json`, CHOIX FICTIF, provisoire), versés au compte de la station.
- La clinique soigne toujours : elle prend au plus ce que le patient possède, sans créer de dette.
- L'intention `station.clinic.care.order` ne donne que le module visité ; le noyau contrôle la présence, fixe le montant et émet `station.clinic.care.purchased`. Une commande renvoyée n'est payée qu'une fois.
- Les soins des passants restent une présentation locale, sans paiement.

Tests : `crates/kernel/tests/features/soins_payants_clinique.feature`.

## Temporisations et vérification

Les temporisations sont des choix fictifs dans `client/data/clinic_activity.json`. La durée des soins passe de 15 à 20 secondes à la demande de JF lors de la validation.

Vérification : `client/tests/passer_clinic.gd` couvre les deux tailles de clinique, le mobilier, l'affectation immédiate d'une chaise, le cycle du passant jusqu'aux soins et le parcours du joueur. `client/tests/passer_dormitory.gd` couvre le repos et le réveil dans les deux tailles de dortoir.
