# Situations exploitables et intentions

- **Statut** : proposé par délégation pour l'incrément 4
- **Date** : 2026-12-08
- **Périmètre** : première interaction avec un contrat de livraison local
- **Réutilise** : projection, perception locale, `Intent`, contrats de livraison,
  délégation et faits existants
- **Hors périmètre** : moteur de quêtes, planification autonome générale,
  résultat garanti, nouvelle primitive d'action

## 1. Principe

Une situation est une vue dérivée d'un état réel du monde. Elle n'est pas une
mission et ne contient aucune promesse de réussite. Elle est visible seulement
dans la frontière de perception du personnage.

La première situation implémentée est un contrat de livraison disponible à la
station d'offre du personnage. Son identifiant est celui du contrat. Le client
peut utiliser cet identifiant avec l'intention existante
`delivery.contract.accept` ; aucune intention ni aucun moteur de quête
spécifique n'est créé.

## 2. Vue

Une situation expose des identifiants et des valeurs du monde :

- un identifiant et un lieu ;
- les parties : station d'offre et station destinataire ;
- un objectif codé ;
- les actions primitives actuellement disponibles ;
- les contraintes vérifiables ;
- les conséquences possibles, sans résultat anticipé.

Les chaînes d'interface ne font pas partie de la vue. La traduction relève du
client et du catalogue de messages.

Une situation n'est produite que pour un contrat au statut `available`. Un
contrat accepté, achevé, échoué ou saisi reste visible comme contrat local si
la projection existante le prévoit, mais ne constitue plus une situation
actionnable.

## 3. Interaction de référence

1. Le monde contient un contrat disponible.
2. Le personnage reçoit la projection de son lieu ; la situation y apparaît.
3. Le joueur choisit l'action `accept_delivery_contract` à partir de cette vue.
4. Le serveur transmet l'intention existante avec l'identifiant du contrat, du
   vaisseau et du caisson.
5. Le noyau vérifie les contraintes avec le validateur d'intentions et les
   contrôles du contrat.
6. En cas d'acceptation, le fait `delivery.contract.accepted` modifie l'état du
   contrat, associe l'exécutant et le caisson, et les échéances ultérieures
   produisent les flux existants.
7. En cas de refus, aucun état n'est modifié par l'intention.

Le joueur peut donc réussir ou échouer selon l'état réel et ses droits. Le
monde peut aussi faire évoluer le contrat entre la perception et l'action ; la
vue n'est pas un verrouillage optimiste. Les organisations et les PNJ peuvent
utiliser le même canal d'intentions avec leurs propres exécutants.

## 4. Garanties

| Identifiant | Garantie |
|---|---|
| SI-T01 | une situation provient d'un contrat disponible réellement présent |
| SI-T02 | une situation est bornée au lieu perçu par le personnage |
| SI-T03 | elle contient lieu, parties, objectif, action, contraintes et conséquences |
| SI-T04 | l'action réutilise `delivery.contract.accept` et ses contrôles existants |
| SI-T05 | une action acceptée produit les faits et l'état du contrat existants |
| SI-T06 | une action refusée ne modifie ni l'état ni le FactLog |
| SI-T07 | la vue est déterministe, rejouable et sans tirage aléatoire |
| SI-T08 | les flux ultérieurs restent ceux du marché et des contrats, sans double registre |

## 5. Évolution autonome

La situation est une lecture. Les échéances du contrat et du marché continuent
à être traitées par `Kernel::advance_to`, indépendamment de la décision du
joueur. Les conséquences individuelles s'inscrivent dans les faits et les
composants existants ; aucune agrégation parallèle n'est créée.
