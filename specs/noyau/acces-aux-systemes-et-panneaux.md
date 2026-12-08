# Composant : accès aux systèmes embarqués et panneaux de contrôle

- **Statut** : validée par JF le 2026-12-07
- **Date** : 2026-12-07
- **Porte visée** : travaux du client et du protocole sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- **Origine** : correction du couplage incorrect entre `pilot`, la passerelle et les MFD spécialisés ; validation par JF du plan séparant `systems.*` et `views.pilot_view`
- **Modifie à validation** : `specs/noyau/vue-pilote.md` (données des MFD et accès), `specs/noyau/mfd-pilote.md` (source des données), `specs/noyau/bord-du-vaisseau.md` (panneaux de contrôle)
- **Suppose** : `specs/noyau/vue-du-vaisseau.md`, `specs/noyau/vue-pilote.md`, `specs/noyau/mfd-pilote.md`, `specs/noyau/amenagement-des-classes.md`, `specs/noyau/classes-et-prereglages.md`
- **Source des règles** : aucune règle de jeu nouvelle ; contrat technique de projection et d'affichage

## 1. Objet

Un système embarqué est un équipement fonctionnel du vaisseau : propulsion, radar,
système électrique, cargaison ou autre système défini au catalogue. Un système peut
être consulté ou commandé par un ou plusieurs panneaux de contrôle.

Un panneau de contrôle est un objet d'affichage placé dans une pièce par
`client/interieurs/`. Sa pièce détermine sa position graphique, mais ne détermine
ni le système auquel il donne accès, ni la projection de données qu'il affiche.

Un panneau peut contenir plusieurs contrôles :

- bouton ;
- manette ;
- interrupteur ou autre contrôle de commande ;
- MFD.

Un MFD est donc un contrôle d'un panneau, et non un panneau autonome. Il est lié à
un système embarqué et à une page d'affichage de ce système.

Exemples :

- un panneau de propulsion dans la salle des machines contient des commandes et
  un MFD de propulsion ;
- un panneau électrique peut être dans la salle des machines ou dans le cockpit ;
- un panneau radar peut être dans le cockpit ou dans un autre emplacement déclaré ;
- plusieurs panneaux peuvent consulter le même système.

La pièce ne sert jamais de clé d'accès aux données.

## 2. Séparation des responsabilités

### 2.1 Noyau et serveur

Le noyau détermine l'état des systèmes et les droits d'accès du personnage. Le
serveur transforme cet état en projections destinées au client.

Le serveur ne lit jamais `client/interieurs/`. Le placement graphique des panneaux
et leur composition restent propres au client. Le serveur ne fait donc pas
confiance au nom ou à la position graphique d'un panneau pour autoriser une
commande.

Toute commande issue d'un bouton, d'une manette ou d'un autre contrôle reste une
intention validée par le serveur. Cette spécification ne définit pas les primitives
de commande.

### 2.2 Client

Le client reçoit les projections et construit l'affichage :

```text
WorldStore
├── sky
├── aboard
├── systems
│   ├── radar
│   ├── propulsion
│   ├── electrical
│   └── ...
└── views
    └── pilot_view
```

`systems.radar` est une projection de système, au même niveau que
`systems.propulsion` et `systems.electrical`. Il n'est jamais un domaine frère de
`systems`.

`views.pilot_view` est une vue composée pour la passerelle. Elle peut utiliser
`sky`, une ou plusieurs projections de systèmes et `radar`, mais elle n'est pas la
source générale des données des MFD.

## 3. Panneaux et contrôles de l'aménagement client

Un meuble utilisable de `client/interieurs/` peut déclarer un panneau de contrôle.
La définition proposée est conceptuellement :

```text
panel
├── subject : système embarqué contrôlé
└── controls
    ├── button
    ├── lever
    ├── switch
    └── mfd
```

Chaque MFD déclare :

- le système embarqué auquel il est lié ;
- la page de ce système ;
- ses réglages d'affichage locaux.

La page ne porte pas la vérité du monde. Elle sélectionne seulement une
présentation des champs reçus dans la projection du système.

Un même système peut avoir plusieurs panneaux. Un même panneau peut contenir
plusieurs contrôles visant des systèmes différents, sous réserve de la
configuration de l'aménagement.

La détection `E` choisit le panneau ou le contrôle proche déclaré par le plan.
Elle ne déduit jamais le système à partir de la pièce, du genre de pièce ou du
nom du dessin.

## 4. Projections de systèmes

Une projection de système doit être indépendante de la vue pilote et de la pièce
où se trouve le personnage. Elle porte au minimum :

- le sujet du système ;
- le tick ou la révision de la projection ;
- l'état de disponibilité ;
- les données de présentation autorisées ;
- les données nécessaires aux pages déclarées par les panneaux.

Le format exact des sujets, des pages et des charges utiles est à fixer dans les
schémas du protocole. Aucun identifiant d'entité supplémentaire ne sera introduit
sans respecter les invariants de confidentialité existants.

Le serveur peut envoyer plusieurs systèmes dans une même mise à jour afin d'éviter
un flux par contrôle graphique. Le client distribue ensuite les données aux
panneaux intéressés.

Les MFD existants NAV, PROP et DATA doivent être migrés pour lire la projection
du système ou des systèmes auxquels ils sont rattachés, au lieu de lire
`pilot.vessel`.

## 5. WorldStore, fraîcheur et réconciliation client

Le `WorldStore` est le magasin local des dernières projections reçues. Il est
alimenté par un seul flux persistant de l'agent de vues et ne lance aucune
requête à l'ouverture d'un panneau.

Pour chaque projection, le magasin conserve :

- la dernière valeur valide ;
- la valeur valide précédente quand la projection est continue ;
- son tick ou sa révision ;
- son instant de réception ;
- son état de fraîcheur ;
- son statut d'accès.

Une réponse `unavailable` ne supprime pas automatiquement la dernière projection
valide. Elle indique que la projection n'est momentanément pas accessible. Une
projection terminée ou remplacée doit toutefois suivre le contrat explicite de
son flux ; le client ne doit jamais confondre absence temporaire et valeur vide.

Chaque mise à jour de projection porte les informations nécessaires à sa
réconciliation :

- un ordre monotone de réception ou de production ;
- le tick ou le temps du monde de l'état ;
- la révision de la projection ;
- un indicateur de continuité ou de rupture quand l'état ne peut pas être
  rapproché du précédent.

Le `WorldStore` refuse les mises à jour anciennes ou déjà appliquées. Entre deux
états continus, il expose au rendu les valeurs interpolables ou l'état de
transition. Une rupture déclarée autorise un replacement immédiat, mais elle ne
doit pas être déduite d'un simple silence ou d'un message `unavailable`.

Les éléments mobiles d'une projection, notamment les plots radar, portent une
clé de suivi fournie par la projection. Le rendu associe les états successifs
avec cette clé, conserve un plot pendant la courte transition prévue et fait
évoluer sa position au lieu de le supprimer puis de le recréer. Un plot nouveau,
perdu, réapparu ou explicitement réinitialisé suit un traitement distinct. Le
client ne fabrique pas une identité de monde pour remplacer une clé absente.

L'ouverture et la fermeture d'un MFD sont donc locales :

1. le panneau déclare le système et la page ;
2. le MFD demande ces données au `WorldStore` ;
3. le `WorldStore` fournit immédiatement la dernière projection ;
4. les mises à jour reçues redessinent les contrôles concernés.

## 6. Coût et montée en charge

Cette tranche ne construit pas l'architecture massive. Elle fixe cependant des
limites qui évitent de la rendre impossible :

- une session possède un seul flux durable ;
- les contrôles ne lancent pas de requêtes individuelles ;
- le serveur calcule chaque projection une seule fois par tick et la réutilise
  pour les sessions concernées ;
- plusieurs systèmes peuvent être regroupés dans une mise à jour ;
- chaque mise à jour porte un tick ou une révision ;
- les deltas, le filtrage par projection et la réconciliation pourront être
  ajoutés sans modifier
  les panneaux ni les pages MFD.

La fréquence et le regroupement exacts des projections restent à définir avec le
volume de données réel.

## 7. Invariants proposés

- **SP-I1.** Un système embarqué est une source de projection ; une pièce n'est
  jamais une source d'autorisation.
- **SP-I2.** Le radar est un système sous `systems.radar`.
- **SP-I3.** Un panneau peut contenir plusieurs contrôles, dont plusieurs MFD.
- **SP-I4.** Un MFD lit la projection de son système déclaré, jamais une vue
  générale choisie par sa pièce.
- **SP-I5.** L'ouverture d'un panneau ne crée aucune requête réseau.
- **SP-I6.** Une projection temporairement indisponible ne détruit pas la dernière
  projection valide du `WorldStore` ; une nouvelle projection est réconciliée
  avec la précédente lorsqu'elle est continue.
- **SP-I7.** Toute commande d'un contrôle est une intention validée par le serveur.
- **SP-I8.** Le serveur ne lit pas les scènes d'aménagement du client.

## 8. Réponses de JF à valider dans la spécification

Les réponses données le 2026-12-07 sont intégrées ainsi :

1. le serveur envoie par tick les projections accessibles, regroupées dans le
   flux existant, sans requête à l'ouverture d'un panneau ;
2. chaque MFD est lié à un seul système et à une page de ce système ;
3. un panneau peut contenir plusieurs contrôles visant des systèmes différents ;
4. l'accès au radar dépend du panneau utilisable et des droits, sans imposer la
   passerelle comme pièce ;
5. les commandes des panneaux feront l'objet d'une spécification séparée ;
6. lors d'une indisponibilité temporaire, le dernier état connu reste affiché ;
   quand une nouvelle donnée arrive, elle est réconciliée avec l'état précédent
   pour éviter une rupture visuelle. Un exemple explicite est l'absence de
   téléportation des plots radar.

La validation finale de cette spécification doit confirmer ces réponses et la
forme exacte des champs de réconciliation dans les schémas du protocole.

## 9. Critères d'acceptation à écrire après validation

- un panneau situé dans une pièce quelconque ouvre le MFD de son système ;
- déplacer le personnage dans une autre pièce ne retire pas l'accès au panneau
  lorsqu'il est à portée ;
- un panneau peut contenir plusieurs types de contrôles ;
- deux panneaux peuvent consulter le même système ;
- le radar est représenté sous `systems.radar` ;
- une réponse temporaire `unavailable` ne vide pas le `WorldStore` ;
- deux images radar successives réconcilient les plots au lieu de les faire
  téléporter ;
- l'ouverture répétée d'un MFD n'envoie aucune requête supplémentaire ;
- les données PROP et DATA ne dépendent plus de `pilot.vessel` ;
- les commandes des contrôles sont refusées ou acceptées par le serveur, jamais
  décidées par le client.
