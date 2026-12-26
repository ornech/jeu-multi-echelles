# Composant : contrebande et douane

- Statut : proposée ; choix de fond de JF du 2026-12-25 (`docs/decisions/2026-12-26-contrebande-et-douane.md`)
- Date : 2026-12-26
- Valeurs : `data/monde-depart/douane.json`, DÉCISION DE CONCEPTION, provisoires, à confirmer par JF

## 1. Objet

Donner au joueur un transport risqué et mieux payé que le commerce ordinaire. Le danger dépend de la destination, et la façon de piloter compte : la douane arrête en vol les vaisseaux qui se montrent.

## 2. Marchandises interdites

CD-R1. Chaque État déclare une courte liste de biens interdits. L'interdiction porte sur l'**entrée depuis un autre État** : le bien circule librement à l'intérieur. Exemple : les médicaments sont libres à Kourou, interdits à Tharsis.

CD-R2. Aucune offre ordinaire ne propose un bien interdit vers un État qui l'interdit, sauf depuis ce même État.

## 3. Le transport discret

CD-R3. Un cinquième gabarit de quête (`specs/noyau/quete-du-colis-personnel.md`, QC-R1 bis) : un habitant, de préférence au bar, propose de porter un bien interdit dans un État qui l'interdit. Le joueur doit avoir un vaisseau à quai. La marchandise est un vrai lot, chargé et déchargé comme les autres.

CD-R4. Le paiement vaut plusieurs fois le fret ordinaire du même trajet. Il est versé en entier à la livraison, sans commission ni taxe portuaire.

CD-R5. L'offre dit le bien, la quantité, la destination, le délai et le risque.

## 4. Les contrôles

CD-R6. **Au quai** : à chaque arrivée depuis un autre État, un tirage à compteur décide d'une inspection. Elle est plus fréquente si quelqu'un à bord a mauvaise réputation dans cet État.

CD-R7. **En vol** : à la sortie d'un saut, une patrouille peut exiger l'inspection d'un vaisseau dont le transpondeur est allumé. Elle laisse le temps de répondre, comme la marine (`specs/noyau/interception.md`). Accepter, ne pas répondre ou perdre le combat mène à l'inspection. Fuir ou repousser la patrouille l'évite, mais coûte de la réputation dans cet État.

CD-R8. Un vaisseau dont le transpondeur est coupé échappe à la douane en vol ; il relève alors de la seule marine (sommation, amende, quais refusés).

CD-R9. Une inspection ne vise que les biens confiés sans papiers et destinés à cet État. Un chargement ordinaire passe toujours. Après une inspection, le vaisseau est laissé tranquille un moment : la patrouille et le quai ne contrôlent pas deux fois le même trajet.

## 5. La sanction

CD-R10. Quand l'inspection trouve quelque chose, pour chaque porteur :

- la marchandise est saisie et la quête échoue ;
- l'amende est la somme promise, avec un minimum. Elle est payée au trésor de l'État dans la limite du crédit, le reste devient une dette ;
- la réputation baisse dans cet État ;
- en cas de récidive dans le délai fixé, les ports de l'État lui sont fermés un temps.

CD-R11. L'amende n'est jamais inférieure au gain perdu : une saisie coûte toujours plus qu'elle n'aurait rapporté.

## 6. Ce que voit le joueur

- PLAN, liste des destinations : ligne « Interdit » avec les biens interdits au lieu choisi.
- Bande d'alerte et COMM : DOUANE, SAISIE, AMENDE, PORTS, chacun avec sa valeur (`specs/noyau/mfd-pilote.md`, 3.2).
- Pendant l'arrêt, la touche de reddition devient ACCEPTER.

## 7. Faits

`vessel.customs.drawn` (tirage au quai), `vessel.customs.cargo.seized` (part saisie), `vessel.customs.inspected` (résultat, par porteur). Schémas dans `schemas/facts/`. Le tirage en vol est porté par `vessel.interception.drawn`. Ces définitions sont figées à la création d'une partie : la contrebande n'existe que dans les parties créées après elle.

## 8. Exigences testées

| Exigence | Test (`crates/server/tests/interception/customs.rs`) |
| --- | --- |
| CD-R1, R3, R4 : bien interdit à destination, payé plusieurs frets | CD-T01 |
| CD-R6, R10 : saisie au quai, amende, échec de la quête | CD-T02 |
| CD-R4 : livraison non contrôlée, payée en entier | CD-T03 |
| CD-R7, R9 : patrouille à la sortie du saut, un seul contrôle | CD-T04 |
| CD-R8 : transpondeur coupé, aucune douane en vol | CD-T05 |
| CD-R6, R7 : patrouille repoussée, vaisseau suspect au quai | CD-T06 |
| CD-R9 : un chargement ordinaire passe | CD-T07 |
| CD-R2 : aucune offre ordinaire interdite | CD-T08 |
| CD-R10 : récidive et fermeture | test unitaire de `crates/kernel/src/customs.rs` |

L'affichage est vérifié par `test_customs`, `test_quest_smuggling` et `test_plan_page` du client.

## 9. Simplification provisoire

Les listes d'interdits et les chances de contrôle sont des données fixes. Elles seront remplacées par des lois votées dans chaque État et par le travail réel des douaniers.
