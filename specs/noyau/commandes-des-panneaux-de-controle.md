# Composant : commandes des panneaux de contrôle

- **Statut** : validée par JF le 2026-12-07
- **Date** : 2026-12-07
- **Porte visée** : intentions du client et contrôles des systèmes embarqués
- **Origine** : suite de `specs/noyau/acces-aux-systemes-et-panneaux.md`
- **Suppose** : `specs/noyau/acces-aux-systemes-et-panneaux.md`, `specs/noyau/squelette-protocole.md`, `specs/noyau/definition-des-regles.md`
- **Modifie à validation** : le protocole des intentions et les spécifications propres aux systèmes commandés
- **Source des règles** : aucune règle de jeu nouvelle dans ce composant

## 1. Objet

Un panneau de contrôle peut afficher un MFD et proposer des contrôles qui
émettent des intentions :

- **bouton** : commande ponctuelle, sans valeur persistante dans le client ;
- **interrupteur** : choix parmi des états déclarés ;
- **manette** : valeur dans une plage ou parmi des crans déclarés ;
- **MFD** : affichage seul ou commande par ses touches, selon la page et le
  système.

Le panneau et ses contrôles sont des données d'aménagement du client. Ils ne
constituent pas une autorité et ne sont jamais lus par le noyau ou le serveur.
Le client ne peut donc pas obtenir un droit en ajoutant ou en modifiant un
contrôle dans une scène locale.

## 2. Contrat d'un contrôle

Un contrôle de panneau déclare dans les données client :

```text
control
├── subject : système embarqué
├── operation : opération déclarée par le système
├── kind : button | switch | lever | mfd
├── value : réglage local éventuel
└── display : réglages graphiques
```

`subject` et `operation` sont des clés de données, jamais des noms de nœuds
Godot. `display` ne traverse pas le protocole.

Un bouton et un interrupteur ne transmettent pas un coefficient calculé par le
client. Ils transmettent une valeur ou une opération déclarée. Une manette
transmet une valeur dans le domaine accepté par l'opération ; le serveur
revalide le type, l'unité, la plage et le pas.

Un MFD sans commande reste une lecture locale d'une projection du `WorldStore`.
Une touche de MFD qui commande un système suit le même chemin qu'un bouton.

## 3. Intention

> **Remplacé le 2026-12-25 pour la poussée** : l'intention est `vessel.thrust.v1` (`pilotage-auto-manuel.md`, 8 bis) ; `system.control.set` n'existe plus.

L'intention proposée est générique pour éviter un type d'intention par bouton :

```json
{
  "type": "system.control.set",
  "type_version": 1,
  "payload": {
    "subject": "propulsion",
    "operation": "thrust_mode",
    "value": "cruise"
  }
}
```

Une commande ponctuelle utilise la même enveloppe avec une opération sans
valeur persistante :

```json
{
  "type": "system.control.activate",
  "type_version": 1,
  "payload": {
    "subject": "airlock_control",
    "operation": "open"
  }
}
```

Les noms `subject`, `operation` et les valeurs admises viennent des définitions
de systèmes et de leurs règles. Aucun nom de système, d'opération ou d'état ne
doit être codé dans le client Godot.

Le serveur associe le personnage à la session, vérifie l'accès au vaisseau et
au système, puis transmet l'intention au validateur du noyau. Le noyau décide
si l'opération est permise et quelles conséquences elle produit. Le client
n'interprète pas une réponse acceptée comme une conséquence : il attend la
projection suivante.

## 4. Accès et sécurité

La pièce, la position graphique du panneau et le nom du nœud ne sont pas des
preuves d'accès. Le serveur ne lit pas `client/interieurs/`.

Le client peut proposer une commande après une interaction locale avec un
panneau, mais le serveur doit valider au minimum :

- que le personnage est à bord du vaisseau concerné ;
- que le système existe à bord ;
- que l'opération est déclarée pour ce système ;
- que le personnage possède l'autorité ou la capacité requise ;
- que la valeur respecte le contrat de l'opération ;
- que l'intention est idempotente.

La notion de proximité exacte d'un panneau n'est pas ajoutée au monde par cette
spécification. Si elle devient une règle de jeu, elle devra faire l'objet d'une
spécification de présence et d'objets du monde ; elle ne pourra pas reposer sur
la seule position graphique du client.

## 5. Retour et synchronisation

Une intention acceptée ou refusée produit le résultat habituel du protocole.
L'acceptation n'est pas une confirmation que l'écran doit appliquer localement :
la projection `systems.<subject>` est la seule source de l'état affiché.

Après une commande :

1. le client envoie l'intention ;
2. le client peut afficher un état local « en attente », sans modifier la
   valeur du monde ;
3. le serveur répond `accepted` ou `rejected` ;
4. la projection du système confirme, corrige ou laisse inchangé l'état ;
5. le `WorldStore` réconcilie la nouvelle projection avec la précédente.

Une perte de connexion ne doit pas provoquer une seconde commande si le client
réémet le même `intent_id`.

## 6. Montée en charge

Les contrôles ne créent pas de connexion propre et ne demandent pas une
projection à chaque appui. Toutes les intentions passent par le flux durable
de la session, et toutes les conséquences reviennent par les projections
groupées du `WorldStore`.

Le serveur peut regrouper les changements de plusieurs systèmes dans une même
mise à jour. La fréquence d'envoi et le regroupement ne changent pas le contrat
des contrôles.

## 7. Invariants proposés

- **CP-I1.** Une scène client ne confère aucun droit.
- **CP-I2.** Toute commande de contrôle est une intention validée par le serveur.
- **CP-I3.** Le client n'envoie ni coefficient ni conséquence calculée.
- **CP-I4.** L'état affiché après une commande vient d'une projection système.
- **CP-I5.** Une commande répétée avec le même `intent_id` est idempotente.
- **CP-I6.** Un contrôle vise un système et une opération déclarés en données.
- **CP-I7.** Les contrôles utilisent le flux durable existant.

## 8. Réponses de JF et statut de validation

Les réponses données le 2026-12-07 sont intégrées ainsi :

1. les contrôles utilisent deux intentions génériques,
   `system.control.activate` et `system.control.set`, validées par la
   définition du système ;
2. les manettes transmettent une valeur discrète parmi des crans déclarés ;
3. pour la tranche actuelle, l'accès est validé par le système et les droits,
   sans position exacte du personnage dans la pièce ;
4. l'affichage est autoritaire : la projection serveur reste la seule valeur
   affichée ; le client peut afficher séparément une commande en attente ;
5. les touches de commande d'un MFD utilisent le même contrat que les boutons
   et les manettes.

La spécification est prête à être validée formellement par JF.

## 9. Critères d'acceptation à écrire après validation

- une scène client modifiée ne permet pas une opération non déclarée par le
  système ;
- une valeur hors plage ou hors pas est refusée par le serveur ;
- un bouton envoie une intention ponctuelle ;
- une manette envoie une valeur déclarée ;
- une commande acceptée ne modifie pas immédiatement l'affichage local ;
- la projection suivante confirme ou corrige l'état ;
- le renvoi du même `intent_id` ne produit pas deux conséquences ;
- une touche de commande MFD suit le même chemin qu'un bouton de panneau.
