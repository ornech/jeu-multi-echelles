# Reprise du flux de suivi du client

- Statut : validée par la demande de JF du 2026-12-14 de corriger les touches qui cessent de répondre jusqu'au redémarrage du client
- Date : 2026-12-14
- Portée : client Godot et processus local `client follow`
- Suppose : `bord-du-vaisseau.md`, `vue-pilote.md`, `connexion-locale.md`

## Problème observé

Quand l'agent de suivi s'arrête, le client marque le bord `ended`. Les actions du bord demandent l'état `aboard` et restent donc inaccessibles. Le client ne recrée pas l'agent ; relancer l'application est le seul moyen de reprendre le flux. Cette terminaison peut venir d'une fermeture de session ou d'une erreur de liaison. Le client ne doit pas interpréter la fin du seul flux de suivi comme une fin définitive de la partie.

## Comportement

1. Une fin du flux conserve la dernière image et l'indication de liaison interrompue. Le client essaie à nouveau le même agent et les mêmes paramètres de connexion, sans fermer l'application ni redemander les identifiants. Il espace ses essais pour éviter une boucle de lancements lorsque le serveur reste indisponible.
2. Seul un nouveau message `aboard` reçu après la reconnexion réactive les actions du bord. Le nouveau flux rétablit aussi l'horloge visuelle, le radar et les MFD ; il ne réinitialise pas la position locale, la tenue ou les autres données de jeu, qui sont réconciliées avec les vues du serveur.
3. Les commandes du pont restent réservées à la vue du pont lorsqu'un écran la recouvre. Une perte de flux ne laisse aucun écran fantôme ni état de blocage permanent après l'arrivée des nouvelles vues.
4. Quitter le client arrête les essais et le processus de suivi. Une erreur persistante reste visible pendant les tentatives.

## Garanties à tester

| Id | Scénario |
| --- | --- |
| RC-T01 | Le flux s'arrête après un pont jouable : l'état interrompu est affiché et un nouvel agent est lancé automatiquement. |
| RC-T02 | Le nouvel agent envoie `aboard` : G et Espace redeviennent utilisables sans reconstruire le client. |
| RC-T03 | Le serveur reste absent : les tentatives sont espacées, l'indication d'interruption reste visible et aucun processus parallèle ne s'accumule. |
| RC-T04 | Fermer le client arrête le processus et les tentatives ; les écrans du pilote et le radar reprennent sur les vues fraîches. |
