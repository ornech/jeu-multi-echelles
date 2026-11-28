# Composant du noyau : service de ravitaillement

- Statut : validée par JF le 2026-11-28
- Code : composant, règles, conservation et scénarios faits le 2026-11-28 (scénarios validés par JF le même jour) ; la donnée et son chargement (section 3.1) arrivent avec les données du monde de référence
- Date : 2026-11-28
- Porte visée : aucune en propre ; troisième spécification du transport de marchandises
- Met en œuvre `docs/decisions/2026-11-28-choix-du-transport.md`, section 2 (acceptée), `docs/decisions/2026-11-28-achats-en-credits.md` (acceptée) et `docs/decisions/2026-11-28-colonie-agricole-et-metaux.md`, section 4 (acceptée)
- Suppose : `specs/noyau/cargaison.md`, `specs/noyau/credits-et-achats.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/marche-de-station.md`, `specs/noyau/cohortes.md`
- Règles servies : `specs/regles/depart-de-ravitaillement.md`, `specs/regles/quantite-d-un-caisson.md`
- Monde de référence : `specs/noyau/colonie-et-navette.md`

## 1. Objet

Faire circuler sans joueur les marchandises entre deux lieux : un cargo conduit par un PNJ charge, paie, fait le plein, part, s'amarre et décharge.

Le composant calcule ce que les règles lisent et exécute ce qu'elles décident.

Hors périmètre : plus de deux lieux par service ; choix d'une route selon le gain ; rémunération du porteur ; plusieurs porteurs coordonnés ; secours après une panne ; équipage ; ce qu'un personnage sait du service ; inscription au journal de bord ; carte et courbes.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| le monde vit sans les joueurs | `CLAUDE.md`, contexte |
| décisions de PNJ émises par des règles | `docs/decisions/2026-11-25-decisions-pnj-par-regle.md` |
| ce qui se compte est entier ; lois de conservation testées | `specs/noyau/conservation.md`, CO-I1, CO-I2 |
| faits liés à l'argent conservés | `docs/decisions/2026-11-27-faits-conserves-et-acces-du-joueur.md` |
| aucune donnée du monde dans le code ; aucune chaîne affichable (A12) | décisions correspondantes |

## 3. Comportement

### 3.1 Données

Un **service** relie un cargo (le **porteur**) à deux lieux.

Fichier `data/monde-reference/service_de_ravitaillement.json`, une ligne par service :

| Champ | Contenu |
| --- | --- |
| `vaisseau` | le porteur ; au plus un service par vaisseau |
| `premier_lieu`, `second_lieu` | deux lieux distincts, rattachés à un corps, avec caisse |
| `acceleration` | accélération de vol voulue, mm/s², entier positif |
| `duree_par_caisson` | temps du monde pour charger ou décharger un caisson, ms |
| `statut`, `source` | des valeurs de la ligne |

Le modèle de données reçoit une vue 15, « ravitaillement » : association DESSERVIR entre un vaisseau et ses deux lieux, avec les champs ci-dessus. Schéma de table, SQL et contrôles du chargeur en sont déduits.

Les services entrent à l'amorçage, après les caisses et les pleins, par identifiant de vaisseau. En production, seul l'amorçage les déclare.

### 3.2 Faits

Genre `world`, émetteur : moteur du monde, version 1, champs entiers à plat.

| Type | Champs | Origine |
| --- | --- | --- |
| `supply.service.declared` | vaisseau, premier lieu, second lieu, accélération, durée par caisson | amorçage, scénario |
| `supply.call.due` | vaisseau, lieu, autre lieu, chargeable ici, chargeable là-bas | composant |
| `supply.call.assessed` | charger, aller à vide | règle `supply_departure` |
| `supply.container.due` | vaisseau, vendeuse, acheteuse, caisson, bien, manque, surplus, capacité, quantité payable | composant |
| `supply.container.assessed` | quantité | règle `supply_container` |

Le composant écrit ensuite les faits existants, qui gardent leurs contrôles : `cargo.container.purchased`, `cargo.container.unloaded`, `vessel.refuel.completed` et `vessel.destination.programmed`. Chacun a pour cause le fait qui l'a déclenché : la décision pour un achat et un départ, l'amarrage pour un déchargement.

### 3.3 Manque, surplus, chargeable

Pour un lieu et un bien :

| Grandeur | Calcul |
| --- | --- |
| réserve normale | consommation de référence du bien, telle qu'une échéance la prendrait à cet instant (habitants, sinon la ligne), × couverture |
| manque | réserve normale − stock − quantité déjà en caissons appartenant à ce lieu, jamais sous 0 |
| surplus | stock − réserve normale, jamais sous 0 |
| quantité payable | solde de l'acheteuse ÷ prix affiché chez la vendeuse, arrondi vers le bas (`specs/noyau/credits-et-achats.md`, section 3.5) |
| part du manque | manque × 1 000 ÷ réserve normale, arrondi vers le bas |

La consommation de référence ne dépend pas du prix : une station chère garde le même manque (choix de JF). Compter ce qui est déjà en caissons évite de livrer deux fois le même manque.

Un bien sans ligne de marché dans l'un des deux lieux ne circule pas.

La **quantité chargeable** d'un lieu vers l'autre se calcule en parcourant les biens du plus grand au plus petit part de manque chez l'acheteuse (à égalité, plus petit code) : pour chacun, le plus petit du manque, du surplus et de la quantité payable avec l'argent restant ; l'argent restant diminue de son montant. La somme est la quantité chargeable.

### 3.4 Quand le porteur décide

Le porteur est **libre** quand il est à quai à l'un de ses deux lieux, sans opération en cours et sans rien dans ses caissons.

Il décide, une fois par tick au plus, quand il est libre et qu'à ce tick :

- une échéance de marché a eu lieu dans l'un de ses deux lieux ; ou
- il vient de s'amarrer ; ou
- il vient de décharger son dernier caisson.

Entre ces moments, aucun fait n'est écrit pour lui.

Ordre dans un tick : échéances des stations ; faits de vol ; fins de chargement et de déchargement ; décisions. Les porteurs se traitent par identifiant croissant.

Le composant écrit `supply.call.due`. Selon la réponse de la règle :

| Réponse | Effet |
| --- | --- |
| charger | un chargement commence ; il dure la durée par caisson |
| aller à vide | départ immédiat vers l'autre lieu (section 3.6) |
| ni l'un ni l'autre | attente |

La durée d'une opération est arrondie au tick supérieur.

### 3.5 Chargement

À la fin d'un chargement :

1. Le caisson est le caisson vide de plus petit identifiant.
2. Le bien est celui dont la part de manque est la plus grande parmi ceux dont le manque, le surplus et la quantité payable sont tous positifs ; à égalité, le plus petit code.
3. Le composant écrit `supply.container.due` ; la règle rend la quantité ; si elle est positive, il écrit l'achat au prix affiché.
4. S'il reste un caisson vide et un bien chargeable, un nouveau chargement commence. Sinon, le porteur part s'il porte quelque chose, et attend s'il ne porte rien.

Si aucun bien n'est chargeable à la fin d'un chargement, aucun fait `supply.container.due` n'est écrit et le point 4 s'applique.

### 3.6 Départ

Au même tick :

1. Plein : `vessel.refuel.completed` de la place libre du réservoir, s'il en reste.
2. `vessel.destination.programmed` vers l'autre lieu, à la plus petite des deux valeurs : accélération du service, ou maximum permis à la masse de départ (`specs/noyau/vol-et-carburant.md`, section 3.4).

### 3.7 Déchargement

À l'amarrage d'un porteur qui transporte du contenu appartenant à ce lieu, les caissons concernés se déchargent un par un, par identifiant croissant, chacun après la durée par caisson. Le fait est écrit à la fin. Après le dernier, le porteur est libre.

### 3.8 État et conservation des faits

L'opération en cours d'un porteur (genre et tick de fin) fait partie de l'état et de l'instantané.

`cargo.container.purchased` est ajouté aux sortes de faits conservées (`data/monde-reference/parametres/conservation.json`).

### 3.9 Refus d'une déclaration

| Code | Cas |
| --- | --- |
| `supply_unknown_vessel` | vaisseau non immatriculé |
| `supply_service_exists` | le vaisseau a déjà un service |
| `supply_no_container` | le vaisseau n'a aucun caisson |
| `supply_unknown_station` | lieu non créé |
| `supply_same_station` | les deux lieux sont identiques |
| `supply_unattached_station` | lieu sans corps |
| `supply_no_account` | lieu sans caisse |
| `supply_bad_value` | accélération ou durée nulle ou négative |

Un fait refusé ne change ni l'état ni le FactLog ; à l'amorçage, il annule le lancement.

## 4. Simplifications

| Identifiant | Simplification (provisoire) | Remplacée par |
| --- | --- | --- |
| `two_stop_service` | un porteur dessert deux lieux fixés en données | le choix d'une route par le porteur |
| `immediate_knowledge` | stocks, caisses et prix des deux lieux connus sur-le-champ | le modèle des connaissances |
| `free_refuel` | plein complet à chaque départ, sans prix ni durée | le carburant comme bien du marché |
| `fixed_handling_time` | durée fixe par caisson, quel que soit le lieu | le travail des équipes et des docks |
| `free_carrier` | le transport n'est pas payé | la rémunération du porteur |
| `no_rescue` | un porteur en panne arrête son service | le secours, avec la navigation |

## 5. Invariants

- **RS-I1** Le service ne crée ni ne détruit de marchandise ni de crédit : il ne les déplace que par des achats et des déchargements.
- **RS-I2** Au moment d'un achat, la vendeuse ne descend pas sous sa réserve normale.
- **RS-I3** Au moment d'un achat, la quantité ne dépasse pas le manque de l'acheteuse, contenus déjà en caissons déduits.
- **RS-I4** Aucun solde n'est négatif et aucun achat du service n'est refusé.
- **RS-I5** Un porteur ne quitte un lieu que chargé, ou à vide parce que l'autre lieu a au moins le seuil à offrir.
- **RS-I6** Aucun fait n'est écrit pour un porteur hors des moments des sections 3.4 à 3.7.
- **RS-I7** Mêmes faits, mêmes décisions, au rejeu complet comme depuis un instantané.
- **RS-I8** Un monde sans service ne reçoit aucun fait nouveau ; les empreintes de référence ne changent pas.
- **RS-I9** Aucun lieu, vaisseau, bien ni valeur du monde n'est nommé dans le code.

## 6. Critères d'acceptation

Les tests au hasard portent sur des mondes de deux lieux dont productions, consommations, caisses et coupures sont tirées au hasard.

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| RS-T01 | 3.3 | Manque, surplus et quantité chargeable retrouvent des cas calculés à la main, dont un où l'argent ne permet qu'une partie des biens. | exemple |
| RS-T02 | 3.4 à 3.7 | Un cycle complet donne la suite de faits attendue, aux ticks attendus. | acceptation |
| RS-T03 | RS-I1 | Sur des mondes au hasard, la somme des soldes et le bilan de chaque bien sont constants. | propriété |
| RS-T04 | RS-I2, I3, I4 | Après chaque achat, réserve de la vendeuse, manque et solde respectent les trois bornes ; aucun achat refusé. | propriété |
| RS-T05 | RS-I5, I6 | Entre deux déclencheurs, un porteur libre n'ajoute aucun fait ; chaque départ vérifie RS-I5. | propriété |
| RS-T06 | RS-I7 | Un instantané pris pendant un chargement, un vol ou un déchargement redonne le même fait suivant. | métamorphique |
| RS-T07 | RS-I8 | Les empreintes de référence existantes sont inchangées. | porte |
| RS-T08 | 3.9 | Chaque code de refus est obtenu, l'état restant inchangé. | négatif |
| RS-T09 | 3.8 | Après suppression des anciens faits, les achats restent lisibles. | exemple |
| RS-T10 | RS-I9 | La garde des identifiants de catalogue ne trouve dans le noyau aucun identifiant de donnée. | négatif |
| RS-T11 | section 7 | Après une coupure du service de 26 semaines, le porteur reprend ses voyages dans les deux sens. | acceptation |

## 7. Scénarios d'acceptation

À écrire en Gherkin après validation, avec l'étiquette `@simplification`, puis à faire valider par JF.

| Id | Règle |
| --- | --- |
| RS-S1 | un porteur charge quand l'autre lieu manque d'au moins le seuil, tous biens réunis |
| RS-S2 | il va à vide chercher la marchandise quand elle est à l'autre lieu |
| RS-S3 | il remplit chaque caisson du bien qui manque le plus, sans entamer la réserve de la vendeuse |
| RS-S4 | il ne charge que ce que l'acheteuse peut payer, et part chercher des recettes pour elle si elle ne peut rien payer |
| RS-S5 | à l'arrivée, la marchandise entre dans le stock de l'acheteuse, caisson par caisson |
| RS-S6 | il fait le plein et repart sans intervention |

## 8. Cas limites

| Cas | Comportement |
| --- | --- |
| acheteuse sans argent, mais l'autre lieu peut acheter | départ vers le lieu où charger pour lui (RS-S4) |
| les deux caisses vides | attente |
| échéance pendant un chargement ou un vol | pas de nouvelle décision ; la suivante voit les nouveaux stocks |
| conditions disparues entre la décision et la fin d'un chargement | le porteur part avec ce qu'il a, ou attend |
| fait de scénario qui déplace le porteur ou vide un caisson pendant une opération | l'opération est abandonnée |
| prix au minimum chez la vendeuse | quantité payable grande mais finie |
| arrivée à vide et rien à charger | nouvelle décision au même tick : retour à vide seulement si l'autre lieu a le seuil |
| porteur à la dérive | plus aucune décision |

## 9. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| service de ravitaillement | `supply service` |
| porteur (cargo d'un service) | `carrier` |
| réserve normale (réserve voulue à la consommation de référence) | `normal reserve` |
| manque / surplus | `shortage` / `surplus` |
| quantité chargeable | `loadable quantity` |

## 10. Questions ouvertes

Aucune.

## 11. Sources

Aucune : règles de conception sans source, composant technique.
