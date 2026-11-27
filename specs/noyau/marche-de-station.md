# Composant du noyau : marché de station (stocks et échéances)

- Statut : proposée, à valider par JF
- Date : 2026-11-27
- Porte visée : G2 (livrable « marché d'une station (prix, stocks) »)
- Suppose : `specs/noyau/application-des-regles.md` (validée) et `specs/noyau/conservation.md` (validée)
- Règles servies : `specs/regles/consommation-selon-le-prix.md` et `specs/regles/prix-de-station.md`
- Périmètre choisi par JF le 2026-11-27 : stocks, production, consommation et prix affiché d'une station ; ni achat, ni monnaie, ni hasard.

## 1. Objet

Tenir, pour chaque couple station et bien (une **ligne de marché**), un stock entier et un prix affiché ; faire avancer la ligne à chaque **échéance de marché** ; garantir la conservation des quantités.

Le composant ne contient aucune formule de comportement : la quantité demandée et le prix viennent des deux règles. Il ne contient aucune valeur du monde : lignes, productions, barèmes et durées sont des faits.

Hors périmètre : achats et ventes, monnaie, transport entre stations, plusieurs stations liées, capacité de stockage, commandes en attente, croyances sur les prix (A8), affichage et courbes (outil d'observation), regroupement des faits d'échéance.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A2 entiers et conservation | architecture §8 | `specs/noyau/conservation.md` (CO-I1, CO-I2, CO-I6) |
| A12 aucune chaîne affichable | architecture | `docs/decisions/2026-11-20-internationalisation.md` |
| Prix locaux | architecture §10 | `docs/decisions/2026-11-20-etablissements.md` (section 6) |
| Contrôles de conservation et de faisabilité des faits de règle (D3) | architecture §16 | `docs/decisions/2026-11-25-decisions-pnj-par-regle.md` |
| Faits émis par le noyau, catégorie horloge (D4) | architecture §16 | même décision |

## 3. Entrées et sorties

Tous les types ci-dessous ont la forme commune des faits traités par les règles : champs à plat, entiers (`specs/noyau/application-des-regles.md`, section 3.1). Tous sont en version 1 et de nature `world`. Leurs schémas sont créés avec le code, après validation.

| Type | Émis par | Champs | Variables apportées (clés) |
| --- | --- | --- | --- |
| `market.line.declared` | moteur du monde (état initial, scénario) | station, bien, stock initial, prix initial, production par période, durée de période, première échéance, bas, haut et pas de la grille du barème | aucune |
| `market.demand_point.declared` | moteur du monde (état initial, scénario) | station, bien, prix, quantité | `demand_schedule` (station, bien, prix) |
| `market.production.set` | moteur du monde (scénario) | station, bien, production par période | aucune |
| `market.period.due` | composant, à l'échéance | station, bien, prix, bas, haut et pas de la grille | `due_station`, `due_good`, `due_price`, `due_grid_min`, `due_grid_max`, `due_grid_step` |
| `market.demand.assessed` | règle `station_demand` | quantité demandée | aucune |
| `market.flows.applied` | composant | station, bien, stock d'ouverture, produit, demandé, consommé, non servi, prix, durée de période | `flows_opening_stock`, `flows_demand`, `flows_price`, `flows_period` |
| `market.price.assessed` | règle `station_price` | prix | aucune |

Le moteur du monde est l'émetteur déclaré de tous ces types (`x-emitters`). Une même grandeur apportée par deux faits porte deux noms (propriétaire unique).

Unités : la station est un identifiant d'entité, le bien un code de classe. Une quantité est un entier dans l'unité indivisible du bien, déclarée en données. Un prix est un entier en unité indivisible du crédit (1/1000 de crédit) pour une unité de marché du bien ; il n'est pas une quantité comptée. Les durées sont en millisecondes du monde.

L'unité indivisible d'un bien doit être petite devant les quantités échangées (ordre de grandeur : une demande d'au moins mille unités par période). Avec des quantités trop grossières, plusieurs prix voisins donnent la même demande entière et le prix ne revient pas à son niveau initial après une coupure.

### 3.1 Déclaration d'une ligne

La déclaration ouvre la ligne dans la région du fait. Le stock initial est une création au motif `market.initial_stock`. Les motifs `market.initial_stock`, `market.production` et `market.consumption` figurent au registre des motifs, en données ; un motif absent refuse la déclaration.

| Code de refus | Cas |
| --- | --- |
| `market_line_exists` | une ligne existe déjà pour ce couple |
| `market_negative_quantity` | stock, prix ou production négatif |
| `market_bad_period` | durée de période nulle, ou durée ou première échéance non multiple du tick de région |
| `market_deadline_past` | première échéance au plus égale au temps du monde de la déclaration |
| `market_bad_grid` | pas nul ou négatif, étendue inférieure au pas ou non multiple du pas |
| `unknown_reason` | motif de création ou de destruction absent du registre |

`market.production.set` remplace la production de la ligne à partir de l'échéance suivante. Il est refusé pour une ligne inconnue (`market_unknown_line`) ou une valeur négative.

Le barème de demande n'est pas contrôlé à la déclaration : un point manquant donne l'erreur `cle_absente` à l'échéance. Un point redéclaré remplace le précédent.

### 3.2 Échéances

1. La ligne a une prochaine échéance : la première déclarée, puis la précédente plus la durée de période.
2. Quand le temps du monde de la région atteint une échéance, le composant enregistre `market.period.due` au tick de cette échéance, avant tout fait d'un tick postérieur.
3. Une avance de plusieurs périodes d'un seul coup traite chaque échéance, dans l'ordre, chacune à son tick. Aucun regroupement.
4. Des échéances simultanées se traitent par identifiant de station puis code de bien croissants ; chaque ligne termine sa chaîne de faits avant la suivante.

Enveloppe : nature `world`, émetteur moteur du monde, région et lieu de la ligne, cause et corrélation données par le fait `market.line.declared`, `produced_by`, exécutant et ordonnateur nuls.

### 3.3 Chaîne d'une échéance

| Étape | Fait | Auteur |
| --- | --- | --- |
| 1 | `market.period.due` | composant |
| 2 | `market.demand.assessed` | règle `station_demand`, déclenchée par 1 |
| 3 | `market.flows.applied` | composant, en réponse à 2 |
| 4 | `market.price.assessed` | règle `station_price`, déclenchée par 3 |

Les faits entrent dans la file d'application dans l'ordre de leur enregistrement ; les faits 3 sont placés dans la même file que les faits de règle. À partir de l'étape 2, chaque fait a pour cause le précédent.

À l'étape 3, le composant calcule :

1. disponible = stock d'ouverture + production ;
2. consommé = le plus petit de la quantité demandée et du disponible ;
3. non servi = quantité demandée − consommé ;
4. nouveau stock = disponible − consommé.

La production est une création au motif `market.production`, la consommation une destruction au motif `market.consumption`. La demande non servie est **perdue** : elle ne s'ajoute pas à la période suivante (simplification provisoire, question Q3).

Le prix porté par les faits 1 et 3 est celui d'avant l'échéance. Le fait 4 fixe le **prix affiché**, lu par la demande à l'échéance suivante : la boucle prix, demande, prix est décalée d'une période.

### 3.4 Erreurs

| Cas | Effet |
| --- | --- |
| la règle de demande échoue, ou aucune n'est en vigueur | ni flux ni prix pour cette échéance ; stock et prix inchangés ; l'échéance suivante reste prévue |
| la règle de prix échoue, ou aucune n'est en vigueur | les flux sont appliqués ; prix inchangé |
| `market.demand.assessed` dont la cause n'est pas l'échéance en cours d'une ligne, ou second pour la même échéance | refusé (`market_unexpected_demand`) |
| quantité demandée ou prix négatif | refusé (`market_negative_quantity`) |
| `market.price.assessed` dont la cause n'est pas le dernier fait des flux d'une ligne | refusé (`market_unexpected_price`) |
| dépassement d'entier | erreur `depassement`, état de la ligne inchangé |

Un fait de règle refusé n'est pas enregistré ; l'appelant reçoit l'erreur typée. Aucune valeur de repli.

### 3.5 Rejeu

L'état d'une ligne (stock, prix, production, grille, période, prochaine échéance) se déduit des seuls faits enregistrés et figure dans l'instantané et l'empreinte d'état. Le rejeu n'engendre aucune échéance et n'exécute aucune règle.

## 4. Invariants

- **MS-I1** Stocks, flux et prix sont des entiers.
- **MS-I2** Pour chaque bien, la somme des stocks égale la somme des stocks initiaux, plus la production cumulée, moins la consommation cumulée.
- **MS-I3** Aucun stock ni prix n'est négatif.
- **MS-I4** consommé + non servi = demandé, et consommé ≤ stock d'ouverture + production.
- **MS-I5** Chaque échéance produit au plus un fait de chaque étape ; aucune échéance n'est sautée ni doublée.
- **MS-I6** Mêmes faits et même avance du temps donnent les mêmes faits, quel que soit le découpage de l'avance.
- **MS-I7** Rejeu complet et rejeu depuis un instantané donnent le même état et la même échéance suivante.
- **MS-I8** Le composant ne contient aucune valeur du monde ni aucune formule de demande ou de prix.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| MS-T01 | porte G2 | Les scénarios PX-M1 et PX-M2 passent sur le noyau avec les fichiers de `regles/`. | porte |
| MS-T02 | MS-I2 | Sur des lignes, productions et demandes tirées au hasard et de longues suites d'échéances, le bilan de chaque bien est exact à chaque tick. | propriété |
| MS-T03 | MS-I3, MS-I4 | Une demande supérieure au disponible vide le stock et donne le non servi exact. | propriété |
| MS-T04 | MS-I5, MS-I6 | Avancer d'un seul coup ou tick par tick donne les mêmes octets de FactLog. | métamorphique |
| MS-T05 | MS-I7 | Rejeu complet et depuis instantané, pris entre deux échéances, donnent la même suite. | métamorphique |
| MS-T06 | section 3.1 | Chaque code de refus est obtenu et le FactLog reste inchangé. | négatif |
| MS-T07 | section 3.2 | Deux lignes à la même échéance se traitent dans l'ordre des identifiants, quel que soit l'ordre de déclaration. | métamorphique |
| MS-T08 | section 3.4 | Chaque cas d'erreur laisse l'état décrit et l'échéance suivante a lieu. | négatif |
| MS-T09 | MS-I6 | La même suite exécutée deux fois donne le même FactLog. | propriété |
| MS-T10 | section 3.1 | Un changement de production entre deux échéances s'applique à la suivante. | exemple |

## 6. Cas limites

- Production nulle ; demande nulle (les flux sont appliqués, la règle de prix échoue sur la division par zéro).
- Stock vide plusieurs périodes de suite.
- Échéance qui tombe au tick d'un autre fait : l'échéance de ce tick est traitée avant les faits soumis à ce tick.
- Ligne sans règle en vigueur : les échéances continuent d'être enregistrées.

## 7. Questions ouvertes

- **Q3** Sort de la demande non servie : perdue (proposé) ou reportée. Bloque : MS-T03.
- Volume : quatre faits par ligne et par échéance. Le regroupement est à étudier quand un banc ou un scénario le demandera ; ne bloque aucun test.

## 8. Sources

Aucune : composant technique. Les sources des deux règles sont dans leurs spécifications.
