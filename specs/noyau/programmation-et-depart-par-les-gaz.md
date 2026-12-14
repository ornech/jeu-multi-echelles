# Composant : programmation et départ par la commande des gaz

- **Statut** : proposée
- **Date** : 2026-12-07
- **Porte visée** : travaux du client Godot sous dérogation
- **Origine** : choix de JF du 2026-12-07 : `1A, 2A, 3A`
- **Décisions complémentaires** : seuil catalogué et validé par le serveur ;
  niveau de poussée maintenu ; relâchement annulateur ; phases exposées par
  une projection serveur dédiée, sans nouvelle physique (réponses de JF du
  2026-12-07)
- **Modifie à validation** : `specs/noyau/ordre-de-depart.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/vue-pilote.md` et `specs/noyau/plan-visuel-du-vol.md`
- **Suppose** : `docs/architecture.md`, `specs/noyau/trajectoire-a-bascule-libre.md`, `specs/noyau/mfd-pilote.md`
- **Source des règles** : décision de conception de JF ; aucune nouvelle valeur du monde n'est fixée ici

## 1. Objet

Séparer la programmation d'un trajet de son départ effectif. La page PLAN
prépare et enregistre la destination dans l'ordinateur de bord ; le vaisseau
ne quitte pas le quai avant que le personnage maintienne la commande des gaz
au-delà du seuil défini par le système.

Le serveur reste l'autorité. Le client transmet uniquement les intentions
correspondant à la programmation, à l'armement et à la commande des gaz. Il
ne déduit jamais le départ d'une animation locale.

## 2. Périmètre

### Inclus

- sélection d'une destination dans PLAN ;
- programmation sans départ ;
- état visuel `PROGRAMMÉ` après acceptation de la programmation ;
- commande des gaz maintenue au-delà d'un seuil ;
- départ autoritaire du noyau après validation de cette commande ;
- phases visibles de la sortie et du trajet ;
- continuité du pare-brise sans rupture entre le hangar et l'espace ;
- référentiel visuel stable par phase ;
- trajectoire de sortie visible avant la scène de croisière ;
- tests de protocole, de noyau, de rejeu des messages et de rendu.

### Exclus

- `HOLD`, `RETREAT` et `ABORT` ;
- contrôle de station et file d'attente ;
- gravité, collision ou nouvelle trajectoire physique ;
- commande de poussée variable pendant un vol déjà commencé ;
- ajout d'une seconde simulation client ;
- changement de la trajectoire à bascule libre existante.

## 3. Contrat de programmation

La sélection d'une station ne produit aucune intention. Elle ne modifie que
la sélection locale de PLAN.

La validation de PLAN produit une intention de programmation. Si elle est
acceptée :

1. le fait `vessel.destination.programmed` est écrit ;
2. la destination et l'accélération sont conservées dans l'ordinateur de bord ;
3. le vaisseau reste à quai ;
4. aucune consommation de carburant ne commence ;
5. aucune position de vol n'est produite ;
6. PLAN affiche `PROGRAMMÉ` et indique que la commande des gaz est attendue.

Une programmation refusée ne produit aucun fait et laisse le vaisseau dans
son état précédent.

La touche `DÉPART` actuelle ne doit plus lancer directement cette intention.
Elle est supprimée ou remplacée par une validation explicitement nommée
`PROGRAMMER`, afin qu'aucun libellé ne laisse croire que le vaisseau est déjà
parti.

## 4. Contrat de départ par les gaz

La commande des gaz est une action maintenue au-dessus d'un niveau de poussée
seuil défini dans les données du catalogue et validé par le serveur. Elle
n'est disponible que si
une destination est programmée et que le personnage est autorisé à agir au
poste.

Le noyau vérifie :

- l'existence d'une destination programmée ;
- l'état du vaisseau à quai ou dans l'état prévu par la programmation ;
- la présence du personnage au poste ;
- la validité de l'accélération programmée ;
- la condition de seuil de la commande ;
- l'absence de départ déjà consommé pour cette programmation.

Une commande maintenue au-delà du seuil déclenche le départ. Le relâchement
avant le seuil annule immédiatement l'armement. Le fait de programmation ne
suffit jamais à lui seul.

Le protocole doit distinguer au minimum :

- la programmation acceptée ;
- la commande des gaz engagée ;
- la commande des gaz relâchée ou interrompue ;
- le départ effectivement accepté ;
- le refus de la commande.

Les noms définitifs des intentions, faits et motifs sont à fixer dans la
spécification de protocole et dans les schémas correspondants. Aucun de ces
noms ne doit être inventé dans le client avant validation.

## 5. Phases visibles du vol

Les phases sont exposées par une projection serveur dédiée, sans introduire
une nouvelle physique du vol. Le client ne transforme pas arbitrairement
`flight=true` en une scène complète.

La séquence minimale est :

```text
PROGRAMMÉ
→ GAZ ENGAGÉS
→ SORTIE DU HANGAR
→ ORBITE DE SORTIE
→ CROISIÈRE
→ TRAJECTOIRE D'ARRIVÉE
→ APPROCHE
→ AMARRAGE
```

Les phases doivent porter leur instant d'entrée et leur référentiel
géométrique lorsque celui-ci change. Une phase absente de la projection ne
doit pas être affichée comme confirmée.

La trajectoire physique actuelle reste celle du noyau. Les noms de phases
décrivent la perception et l'affichage ; ils ne constituent pas une nouvelle
physique.

## 6. Continuité du pare-brise

La vue du cockpit ne bascule pas instantanément de l'intérieur du hangar à
une planète.

Pendant `PROGRAMMÉ` et `GAZ ENGAGÉS` :

- le décor intérieur reste visible ;
- l'extérieur n'est pas remplacé brutalement ;
- les indicateurs du cockpit montrent l'état de la séquence.

Pendant `SORTIE DU HANGAR` :

- la caméra conserve la continuité avec le vaisseau ;
- l'ouverture, les structures proches et les repères du quai sont visibles ;
- le fond spatial apparaît progressivement ;
- aucun astre lointain ne peut être repositionné comme un élément attaché au
  vaisseau.

À partir de `ORBITE DE SORTIE`, la scène extérieure peut devenir dominante.
Le changement de référentiel doit être explicite, continu et testable sur une
suite de messages.

## 7. Référentiels visuels

Chaque objet de la scène doit être placé dans un référentiel déclaré :

- intérieur du vaisseau ;
- structures locales du quai ;
- repère orbital du corps central ;
- repère interplanétaire de la trajectoire.

Le vaisseau, les astres et la caméra ne doivent pas être recalculés dans un
même repère implicite. La caméra ne doit pas suivre automatiquement la
destination au point de faire suivre un astre par le vaisseau.

Le passage d'un référentiel au suivant doit conserver la position apparente
des objets communs. Cette continuité devient un test de rejeu visuel.

## 8. Invariants

- **DG-I1.** Sélectionner une destination n'envoie aucune requête.
- **DG-I2.** Programmer une destination acceptée laisse le vaisseau à quai et sans consommation.
- **DG-I3.** Aucun départ n'est accepté sans commande des gaz maintenue au-delà du seuil.
- **DG-I4.** Le départ est décidé par le serveur et observé dans une projection.
- **DG-I5.** Le client n'avance ni le monde, ni le FactLog, ni la trajectoire.
- **DG-I6.** La transition du cockpit ne remplace jamais instantanément le hangar par une scène planétaire.
- **DG-I7.** Un astre fixe dans un référentiel donné ne se déplace pas avec le vaisseau sans cause fournie par la projection.
- **DG-I8.** Chaque phase affichée est soit reçue, soit explicitement définie comme interpolation visuelle autorisée.

## 9. Critères d'acceptation

| Id | Exigence | Test |
|---|---|---|
| DG-T01 | DG-I1 | Changer la sélection de PLAN n'envoie aucune requête. |
| DG-T02 | DG-I2 | Programmer une destination acceptée laisse le vaisseau à quai et sans consommation. |
| DG-T03 | DG-I3 | Une commande des gaz relâchée avant le seuil ne produit aucun départ. |
| DG-T04 | Départ | Une commande maintenue au-delà du seuil produit un départ unique et observable. |
| DG-T05 | DG-I4 | Le rejeu reproduit la programmation, l'engagement des gaz et le départ dans le même ordre. |
| DG-T06 | Phases | La projection expose les phases dans l'ordre prévu, sans phase fantôme. |
| DG-T07 | Continuité | Une suite de messages de sortie ne provoque aucune rupture de caméra ni de décor. |
| DG-T08 | Référentiels | Un astre ne suit pas le vaisseau lors du changement de référentiel. |
| DG-T09 | Non-autorité | Le rendu client ne produit aucune intention ni modification du monde. |
| DG-T10 | PLAN | Après programmation, PLAN affiche l'état programmé et l'action attendue, sans bouton DÉPART trompeur. |

## 10. Décisions arrêtées

- **DG-D1.** Le seuil des gaz est une valeur de catalogue ; le serveur la
  valide et le client ne fait que l'afficher et transmettre l'intention.
- **DG-D2.** Le seuil porte sur le niveau de poussée maintenu, pas sur une
  durée minimale.
- **DG-D3.** Le relâchement avant le seuil annule immédiatement l'armement.
- **DG-D4.** Les phases sont exposées par une projection serveur dédiée ;
  elles ne constituent pas une nouvelle physique du vol.
