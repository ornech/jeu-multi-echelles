# Composant : état local du client (dernière vue et intentions non confirmées)

- Statut : proposée par Claude le 2026-12-12 sur demande de JF ; non validée
- Date : 2026-12-12
- Code : client seulement ; aucun changement du noyau ni du serveur
- Porte visée : jalon Commerce, bloc B9 (`docs/decisions/2026-12-12-bloc-b9-etat-local-du-client.md`, proposée, complète A2 et A9) ; aucun code avant validation
- Suppose : `specs/noyau/bord-du-vaisseau.md` (vue du bord, déplacements, BV-T06) ; `specs/noyau/client-connexion.md` ; `docs/decisions/2026-11-20-frontiere-client.md` (acceptée : le client n'envoie que des intentions, A15)
- Source des règles : réponses de JF du 2026-12-12 (le serveur tranche sur les faits du monde, pas sur ce que fait le client ; étude de spécification demandée) ; le reste est de la conception de Claude, à valider

## 1. Objet

Si le serveur est lent, saturé ou coupé, le joueur ne doit rien perdre de ce qu'il vient de faire à bord, et le client ne doit pas se contredire quand le serveur répond tard. Exemple : le joueur pose une caisse sur l'emplacement 2 ; le serveur ne répond pas ; le joueur continue de marcher ; à la reconnexion, la pose est présentée au serveur, qui l'accepte ou la refuse comme n'importe quelle intention.

Principe : deux natures d'information, traitées différemment.

| Nature | Exemples | Qui en est maître |
| --- | --- | --- |
| Réalité du client | position dans la pièce, contenu des mains, marche, intention en attente | le client |
| Fait du monde | caisse en soute à l'emplacement 1, pièce où se trouve le personnage, contrat, solde | le serveur (le FactLog), jamais le fichier |

Le fichier local n'est jamais une source de faits du monde : il ne sert qu'à afficher et à rejouer des intentions.

Hors périmètre : passagers et équipement à bord (ils ne dépendent pas d'une action du joueur ; le fichier garde seulement leur dernière vue) ; stockage côté serveur ; multijoueur massif.

## 2. Contenu du fichier

Un fichier par personnage joué, dans le dossier utilisateur du client :

- la dernière vue reçue : tick, `aboard`, soute, aire de dépôt ;
- la file des intentions non confirmées : numéro local, type, paramètres, tick de la vue sur laquelle elle s'appuyait, état (en attente, envoyée, confirmée, refusée, abandonnée) ;
- la réalité du client : pièce affichée, position, caisse en main.

Interdits : aucune clé, aucun identifiant de connexion, aucune donnée privée (le fichier ne porte que ce que le joueur voit).

## 3. Comportement

### 3.1 Écriture
Le fichier est réécrit à chaque changement de la file et au plus une fois par seconde pour la vue. L'écriture est atomique (fichier temporaire puis renommage) : un arrêt brutal laisse l'ancien contenu intact.

### 3.2 Mode dégradé
Sans réponse du serveur pendant un délai, ou connexion perdue : le client continue d'afficher la réalité du client, les intentions restent en file, et une ligne d'état dit qu'elles sont en attente. Aucune n'est présentée comme acceptée.

### 3.3 Reconnexion
1. Le client reçoit une vue fraîche.
2. Pour chaque intention en attente, dans l'ordre : si la vue fraîche montre déjà son effet (caisse déjà en soute à cet emplacement), elle est marquée confirmée sans renvoi ; sinon elle est envoyée et le serveur la valide comme toute intention.
3. Un refus met la réalité du client en accord avec la réponse (comme un refus de placement aujourd'hui) et abandonne les intentions suivantes qui en dépendaient, avec un texte traduit.
4. Une intention plus ancienne que le délai de péremption est abandonnée sans envoi, avec un texte traduit.

Le test « l'effet est-il déjà dans la vue ? » remplace une déduplication côté serveur : c'est ce qui évite un double placement si la réponse s'est perdue. Aucun changement du serveur.

### 3.4 Fichier absent, illisible ou d'un autre personnage
Le client l'ignore et repart de la vue du serveur. Il ne bloque jamais la connexion.

## 4. Invariants

- **EL-I1.** Le fichier n'est jamais lu comme un fait du monde : tout fait affiché après une reconnexion vient de la vue fraîche.
- **EL-I2.** Aucune intention n'est rejouée sans être validée par le serveur.
- **EL-I3.** Aucune clé ni aucun identifiant de connexion dans le fichier ni dans les traces.
- **EL-I4.** Aucune chaîne affichable en dur (A12).

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| EL-T01 | 3.1 | Une intention émise puis un redémarrage simulé : la file relue est identique. | exemple |
| EL-T02 | 3.1 | Une écriture interrompue laisse le fichier précédent lisible. | négatif |
| EL-T03 | 3.2 | Serveur muet : la caisse posée reste affichée, marquée en attente, et la file la garde. | exemple |
| EL-T04 | 3.3 | À la reconnexion, une pose dont l'effet est déjà dans la vue est confirmée sans renvoi. | exemple |
| EL-T05 | 3.3 | Une pose refusée remet la caisse en main ou sur l'aire et abandonne l'intention suivante qui en dépendait. | exemple |
| EL-T06 | 3.3 | Une intention périmée n'est pas envoyée et le joueur en est informé. | exemple |
| EL-T07 | 3.4 | Un fichier absent, corrompu ou d'un autre personnage laisse la connexion se faire normalement. | négatif |
| EL-T08 | EL-I3 | Le fichier ne contient aucune clé ni aucun identifiant de connexion. | négatif |

## 6. Questions pour JF (fermées)

1. Délai de péremption d'une intention : 5 minutes de jeu, 1 heure, ou jamais (toujours rejouée) ? (DÉCISION DE CONCEPTION, paramètre du client.)
2. Après un refus, abandonner seulement les intentions qui en dépendent (recommandé) ou toute la file ?
3. Y a-t-il des intentions qu'on ne met jamais en file hors ligne (par exemple départ, ordre à l'équipage) ?
