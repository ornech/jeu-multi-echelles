# Composant : commande du système de propulsion

- **Statut** : validée par JF le 2026-12-07
- **Date** : 2026-12-07
- **Porte visée** : commande d'un système embarqué par panneau de contrôle
- **Origine** : `specs/noyau/commandes-des-panneaux-de-controle.md`
- **Modifie à validation** : `specs/noyau/vol-et-carburant.md`, `specs/noyau/ordre-de-depart.md`, `specs/noyau/mfd-pilote.md`
- **Suppose** : `specs/noyau/acces-aux-systemes-et-panneaux.md`, `specs/noyau/commandes-des-panneaux-de-controle.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/trajectoire-a-bascule-libre.md`, `specs/noyau/classes-et-prereglages.md`
- **Compléments prévus** : une spécification des incidents et de la dégradation de propulsion
- **Source des règles** : aucune source nouvelle ; règles de conception à valider

## 1. Objet

Le système de propulsion reçoit une consigne générale de propulsion choisie
par le joueur. Cette consigne peut être modifiée :

- avant le départ, pour programmer le vol ;
- pendant le vol, sous réserve des limites du système et du vol.

Le panneau de contrôle peut présenter une manette à crans, un MFD et des
commandes complémentaires. La pièce où se trouve le panneau n'est pas une
condition de la règle de propulsion.

Cette spécification définit le transport de la consigne et son intégration à
l'état du système. Elle ne définit pas encore les pannes, la dégradation ou la
casse des éléments.

## 2. Données de propulsion

La fiche du système de propulsion déclare en données :

- la clé du système ;
- les équipements de propulsion présents et leurs identifiants ;
- les groupes d'équipements commandables ;
- les valeurs ou crans de consigne disponibles ;
- l'ordre des crans ;
- pour chaque cran, une clé et une consigne normalisée en virgule fixe ;
- pour un groupe, ses propres crans compatibles avec tous ses membres ;
- l'échelle de la consigne, de 0 à 10 000 ;
- les conditions d'utilisation ;
- l'autorité requise ;
- les éventuelles limites avant départ et en vol.

Une valeur de 3 000 représente 30,00 % de la consigne normalisée. Ces valeurs
expriment une demande au système, et non une poussée garantie. Le client ne
fabrique ni la valeur, ni le nombre de crans, ni la conversion entre consigne,
poussée et accélération.

La fiche d'un panneau client associe sa manette au sujet `propulsion`, à
l'opération de réglage de la consigne et à une cible : un équipement ou un
groupe d'équipements. Le MFD peut proposer de changer cette cible parmi les
équipements et groupes déclarés par le système. Il ne peut ni créer une cible,
ni ajouter un équipement à un groupe.

Lorsqu'un groupe est ciblé, une seule consigne générale est transmise pour
l'ensemble du groupe. Chaque équipement tente de la suivre selon ses propres
capacités et son propre état. Aucun équipement n'est directeur et la commande
ne garantit pas une poussée identique entre les membres.

### 2.1 Structure logique des tables

Les définitions sont réparties dans des tables dédiées :

- `moteur_propulsion` : définition d'un moteur commandable et ses paramètres
  de réponse ;
- `cran_propulsion` : clé nommée, ordre et consigne normalisée d'un moteur ;
- `groupe_propulsion` : définition d'une cible collective ;
- `membre_groupe_propulsion` : moteurs de la définition de groupe ;
- `cran_groupe_propulsion` : crans compatibles exposés par le groupe.
- `groupe_propulsion_installe` : groupe utilisable par un système installé ;
- `membre_groupe_propulsion_installe` : composants membres de ce groupe.

Les instances réellement installées à bord restent les `COMPOSANT` du système
du vaisseau. Une instance de composant de propulsion référence une définition
de `moteur_propulsion`. Un groupe utilisable par un vaisseau référence les
instances installées correspondantes ; une scène client ne peut pas créer cette
relation.

## 3. Commande avant départ

> **Remplacé le 2026-12-25 pour la poussée** : l'intention est `vessel.thrust.v1` (`pilotage-auto-manuel.md`, 8 bis) ; `system.control.set` n'existe plus.

À quai ou dans une situation autorisant la programmation d'un départ, le
personnage choisit un cran de propulsion sur le panneau.

Le client émet :

```json
{
  "type": "system.control.set",
  "type_version": 1,
  "payload": {
    "subject": "propulsion",
    "operation": "thrust_setpoint",
    "target": "engine-or-group-key",
    "value": "setpoint-key"
  }
}
```

`setpoint-key` est une clé de donnée du catalogue, non un texte affiché. Le
serveur résout cette clé vers la consigne normalisée déclarée pour la cible ;
le client ne transmet pas directement la valeur calculée.
`target` est l'identifiant d'un équipement ou d'un groupe déclaré par le
vaisseau.

Le serveur vérifie :

- que le personnage contrôle le panneau au sens des droits du système ;
- que le vaisseau possède une propulsion compatible ;
- que la cible est un équipement ou un groupe déclaré ;
- que la consigne existe ;
- que la consigne est utilisable dans la situation présente ;
- que la commande respecte l'idempotence de l'intention.

L'acceptation ne modifie pas immédiatement l'écran. La projection
`systems.propulsion` porte ensuite :

    - la consigne demandée ;
    - la consigne effectivement retenue ;
- son état de validation ;
- les valeurs calculées nécessaires au MFD.

Le départ utilise la consigne validée selon `ordre-de-depart.md` et
`vol-et-carburant.md`. La relation exacte entre un cran et l'accélération du
vol doit être portée par les données de propulsion.

## 4. Commande pendant le vol

Pendant un vol, le même contrôle peut demander une autre consigne. Cette
demande ne réécrit pas directement la trajectoire dans le client.

Le noyau vérifie :

- que le changement est autorisé par le système ;
- que la cible reste disponible et commandable ;
- que le vaisseau dispose de la propulsion nécessaire ;
- que le cran est compatible avec le segment actuel du vol ;
- que la consommation et la trajectoire peuvent être recalculées ;
- que la commande ne viole pas une limite déclarée.

Une commande acceptée produit une consigne dans le `LiveState`. Chaque moteur
tente de suivre cette consigne selon sa capacité, sa montée en puissance, ses
limites et son état. La poussée effective est le résultat de cette simulation ;
elle peut différer temporairement ou durablement de la consigne. La position et
la trajectoire futures sont recalculées par le noyau selon les règles de vol.
Le client attend les projections suivantes.

Les détails mathématiques du changement de trajectoire, de la consommation
transitoire et de la bascule sont à ajouter à une modification dédiée de
`vol-et-carburant.md` et de `trajectoire-a-bascule-libre.md`. Cette
spécification ne remplace pas ces équations.

## 5. Autorité et notion de panneau

Pour la tranche actuelle, le client déclenche la commande après une interaction
locale avec le panneau. Le serveur ne lit pas la scène Godot et ne vérifie pas
la position exacte du personnage devant le meuble.

L'autorisation serveur repose donc sur :

- le personnage à bord du vaisseau ;
- l'existence du système de propulsion ;
- le droit déclaré pour commander ce système ;
- la situation du vaisseau ;
- la validité de l'opération et de sa valeur.

Cette approximation ne signifie pas que n'importe quel panneau client crée un
droit. Un client modifié peut seulement tenter une intention ; le serveur
refuse toute opération non autorisée.

La présence physique exacte devant un panneau deviendra une spécification
séparée si elle doit avoir une conséquence de jeu.

## 6. Projection `systems.propulsion`

La projection pousse, au minimum :

- le tick ou la révision ;
- la consigne demandée ;
- la consigne effective ;
- l'état du système ;
- le motif ou l'état d'attente d'une commande, s'il est affichable ;
- la poussée et l'accélération effectives ;
- les valeurs de carburant et de masse utiles au MFD ;
- les limites actives ;
- un indicateur de continuité pour la réconciliation.

Une commande en attente ne remplace pas la consigne effective dans l'affichage.
Le MFD peut afficher séparément « commande en attente » avec les paramètres
de la demande locale.

La projection peut annoncer un incident ou une baisse de performance, mais la
cause, la dégradation durable et la casse relèvent de la future spécification
des incidents de propulsion.

## 7. Incidents, dégradation et casse

Le système conserve la possibilité qu'une poussée excessive ou une commande
incompatible entraîne :

- une dégradation d'un élément ;
- une baisse de performance ;
- une indisponibilité partielle ;
- dans un cas extrême, une casse.

Ces effets ne sont pas codés par cette spécification. Ils devront être définis
dans un module séparé avec :

- les seuils et conditions ;
- les éléments affectés ;
- les faits produits ;
- la conservation des valeurs ;
- les projections révisées ;
- les conséquences sur les vols en cours.

En l'absence de cette spécification, une commande dangereuse est refusée par le
validateur ; elle ne provoque pas de dégradation implicite.

## 8. Invariants proposés

- **PR-I1.** La manette transmet une clé de cran déclarée, jamais un coefficient
  inventé par le client.
- **PR-I2.** La commande transmet une consigne générale ; elle ne transmet pas
  une poussée effective calculée par le client.
- **PR-I3.** Une commande vise un équipement ou un groupe déclaré, jamais une
  cible créée par la scène client.
- **PR-I4.** Le serveur valide toute commande avant toute conséquence.
- **PR-I5.** La consigne demandée et la poussée effective sont distinctes.
- **PR-I6.** La poussée effective affichée vient de `systems.propulsion`.
- **PR-I7.** Une commande en attente ne modifie pas optimistement l'état affiché.
- **PR-I8.** Les commandes avant départ et en vol utilisent le même contrat
  générique, avec des règles de validité différentes.
- **PR-I9.** Aucun effet de dégradation ou de casse n'existe sans la
  spécification dédiée des incidents.
- **PR-I10.** La pièce et le meuble client ne constituent pas une preuve de droit.

## 9. Décisions validées

1. Les crans de propulsion doivent-ils être des clés déclarées par chaque
   système, avec leurs valeurs et leurs conditions dans le catalogue ?
   **Validé par JF : oui, avec une consigne normalisée de 0 à 10 000.**

2. La consigne doit-elle être modifiable avant départ et pendant le vol avec le
   même contrôle, `system.control.set` ?
   **Validé par JF : oui.**

3. Le serveur doit-il refuser une commande dangereuse tant que les règles
   d'incident et de dégradation ne sont pas spécifiées ?
   **Validé par JF : oui.**

4. L'accès de la tranche actuelle doit-il être validé par les droits déclarés
   sur le système, le client déclenchant la commande depuis le panneau sans
   position physique exacte connue du serveur ?
   **Validé par JF : oui.**

5. Une commande en vol doit-elle attendre la projection confirmant la nouvelle
   consigne effective, sans changement optimiste du MFD ?
   **Validé par JF : oui.**

6. Le MFD doit-il permettre de cibler un équipement ou un groupe déclaré par le
   système, avec une consigne générale appliquée indépendamment par chaque
   membre du groupe ?
   **Validé par JF : oui ; le groupe déclare ses propres crans nommés
   compatibles avec ses membres.**

## 10. Critères d'acceptation à écrire après validation

- une consigne absente du catalogue est refusée ;
- une cible absente du catalogue est refusée ;
- une commande autorisée avant départ met à jour la consigne après projection ;
- une commande en vol valide modifie la consigne après validation ;
- la poussée effective peut monter progressivement vers la consigne ;
- une poussée effective différente de la consigne est reflétée par la projection ;
- une commande non autorisée ne change ni la consigne ni la trajectoire ;
- l'affichage distingue une consigne demandée d'une consigne effective ;
- une commande en attente n'altère pas la valeur effective ;
- une commande dangereuse est refusée tant que le module d'incidents n'est pas
  validé ;
- un client modifié ne gagne aucun droit en ajoutant un panneau local.
