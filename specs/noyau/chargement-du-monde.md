# Composant : chargement du monde

- Statut : même statut que `specs/noyau/vue-pilote.md`, dont le texte est repris sans changement de fond le 2026-12-25 (plafond de 3 000 mots par spécification, `CLAUDE.md`)
- Date : 2026-12-25
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Origine : `specs/noyau/vue-pilote.md`, 3.6, demande de JF du 2026-12-04
- Suppose : `specs/noyau/vue-pilote.md`
- Source des règles : aucune règle de jeu ni valeur du monde ajoutée

## 1. Objet

La barre de progression montrée entre la connexion et la vue du bord.

## 2. Comportement

Après « Se connecter », tant que le client n'a pas reçu ce qu'il lui faut pour afficher le monde, il montre une barre de progression (gaugebar) au lieu de la vue du bord.

- **Étapes.** Les types de données attendus sont, dans l'ordre : connexion de l'agent, ciel (`sky`), bord (`aboard`), pilote (`pilot`), radar (`radar`). La liste est dans `client/data/pilote.json`, réglage du client.
- **Avancement.** La barre avance d'un cran à la première réception de chaque type.
- **Libellé.** Sous la barre s'affiche le libellé traduit du type reçu en dernier, et le nombre de types reçus sur le nombre attendu. Exemple : « Bord reçu — 3 / 5 ».
- **Fin.** Quand tous les types sont reçus, la vue du bord remplace la barre.
- **Échec.** Si l'agent de suivi s'arrête avant, la barre reste et le motif s'affiche en dessous, avec `client.feed_ended`.

Détail (demande de JF du 2026-12-04 : « bien plus de granularité sur les informations chargées, chaque fichier ou donnée, mais en limitant les requêtes au serveur ») :

- **Élément chargé.** Sous la barre, sur une seule ligne, l'élément chargé en dernier ; le suivant le remplace (demande de JF du 2026-12-04). Les éléments, dans l'ordre d'arrivée :
  - chaque fichier local du client (textes, réglages du bord, de la vue pilote, du radar) ;
  - la position reçue à la connexion, avec le nom du lieu ;
  - chaque astre du ciel, avec son rayon ;
  - le plan du vaisseau (nombre de pièces et de portes), l'équipage (nombre de membres) et la pièce du personnage ;
  - l'astre central et le vol en cours, ou l'absence de vol ;
  - le nombre de plots du radar, ou son état.
- **Sans requête de plus.** Ces lignes sont tirées des messages déjà reçus, et seulement de la première réception de chaque type : le chargement n'ajoute aucune requête au serveur.
- **En attente.** Une ligne nomme les types encore attendus. Exemple : « En attente : ciel, pilote ».
- **Silence du serveur.** Si l'agent tourne et qu'un type manque encore après le délai de `pilote.json` (10 s), le motif s'affiche sous la barre. Exemple : « Le serveur n'a pas envoyé : ciel, pilote. Il est sans doute plus ancien que le client : relancez-le. »

## 3. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| VP-T12 | 2 | Une suite de messages donnée fait avancer la barre d'un cran par type reçu pour la première fois, affiche le libellé du dernier type reçu, et montre la vue du bord après le dernier type attendu, pas avant. | exemple |
| VP-T13 | 2 | La ligne du chargé affiche un seul élément à la fois ; la suite des éléments porte un par fichier local, une par astre du ciel, et les lignes du bord, du pilote et du radar, chacune une seule fois même si le type revient ; la ligne d'attente nomme les types manquants ; aucun appel à l'agent de vues n'est fait pendant le chargement. | exemple |
| VP-T14 | 2 | Un serveur qui n'envoie que `aboard` et `radar` laisse la barre en place et, passé le délai, affiche le motif nommant le ciel et le pilote. | négatif |
