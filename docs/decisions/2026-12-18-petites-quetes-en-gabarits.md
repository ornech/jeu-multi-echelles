# Décision : petites quêtes en mini-scénarios décrits par des gabarits

- **Date** : 2026-12-18
- **Statut** : acceptée (JF, 2026-12-18, sur instruction écrite à distance ; statut inscrit par Claude)
- **Modifie** : `2026-11-20-liberte-d-action.md`, section « Objectifs du joueur », première puce (« Pas de quêtes scriptées… »), à l'acceptation
- **Concerne** : `2026-12-08-contrats-autonomes-et-transports.md` ; `2026-11-25-decisions-pnj-par-regle.md` ; `docs/experience-joueur.md` (§1.4, §3.6) ; objets personnels du noyau
- **Origine** : demande de JF du 2026-12-18 (« il manque des PNJ qui nous permettraient de faire des sortes de petites quêtes avec des récompenses de divers ordres ») ; choix de JF : forme « mini-scénario », premier PNJ « colis personnel », première récompense non monétaire « objet », calendrier « dérogation maintenant » ; rédaction de Claude

## 1. Problème

Les contrats autonomes donnent au joueur du travail de transport payé en monnaie. Aucun PNJ ne demande un service personnel, et aucune récompense autre que l'argent n'existe. Les besoins purement émergents ne suffisent pas, à ce stade, à faire exister de petites quêtes lisibles. Or la décision acceptée sur la liberté d'action exclut les quêtes scriptées.

## 2. Décision

La première puce de la section « Objectifs du joueur » de `2026-11-20-liberte-d-action.md` est lue ainsi, à l'acceptation :

> Les objectifs naissent de la situation. Exception : de petites quêtes en mini-scénarios simples, décrites par des gabarits en données. Chaque gabarit est porté par un PNJ demandeur et se déclenche à partir de l'état du monde. Ses étapes sont des combinaisons de primitives (contracter, se déplacer, transférer) et ses textes sont des clés traduites. Toute sortie du scénario est réglée par le monde, pas par le gabarit : destinataire mort ou parti, objet volé, délai dépassé.

Conséquences de cette formulation :

| Point | Règle |
| --- | --- |
| Gabarit | donnée de catalogue, transmise au noyau comme fait de définition ; aucun gabarit codé en dur |
| Étapes | fixes et ordonnées ; chacune est une combinaison de primitives existantes, jamais une action scriptée |
| Déclenchement | par une règle du moteur à partir de l'état du monde (PNJ présent, objet, destinataire existant), avec tirage déterministe |
| Textes | clés traduites à chaque étape ; aucune chaîne affichable dans le noyau |
| Sortie du scénario | réglée par le monde (faits ordinaires) ; le gabarit ne prévoit pas de branche pour chaque cas |
| Monde sans joueur | un PNJ peut prendre la quête, comme pour les contrats autonomes |

## 3. Dérogation de phase

La phase en cours est 3 bis (Commerce). Ce travail est anticipé : il est inscrit au tableau des dérogations de `docs/feuille-de-route.md`, avec renvoi à la présente décision.

## 4. Première tranche

- PNJ demandeur : un habitant qui confie un colis personnel à remettre à un destinataire nommé dans un autre lieu.
- Récompense : un objet, remis par le demandeur ou le destinataire, en plus ou à la place d'une somme.
- Spécification à rédiger dans `specs/noyau/`, puis validation de JF avant tout code.

## 5. À l'acceptation

JF passe le statut à « acceptée » et met à jour l'index ; l'ancienne décision prend le statut « acceptée, modifiée par 2026-12-18-petites-quetes-en-gabarits.md ». Tant que la présente décision est proposée, la décision de 2026-11-20 fait foi et aucun code de quête n'est écrit.
