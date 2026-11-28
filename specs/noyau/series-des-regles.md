# Composant du noyau : séries des règles

- Statut : validée par JF le 2026-11-28 (d'abord par délégation, puis sur compte rendu)
- Date : 2026-11-28
- Porte visée : G3
- Met en œuvre `docs/decisions/2026-11-28-series-des-regles.md` (acceptée le 2026-11-28)
- Amendée le 2026-11-28 (réponses de JF) : section 3.8, SE-I10 et SE-T13, selon `docs/decisions/2026-11-28-passe-detruit.md` (acceptée le 2026-11-28)
- Complète `specs/noyau/chargeur-de-regles.md` (fichier de règle) et `specs/noyau/application-des-regles.md` (application)

## 1. Objet

Donner à une règle le passé dont elle a besoin sans garder ni rejouer les faits : la règle déclare une série, le noyau tient les totaux par clé et par période, la règle les lit.

Hors périmètre : résumés par semaine, copie en base, historique initial, retrait d'une série, accès d'un acteur à une série.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| série dans l'état du noyau, tenue une seule fois, totaux entiers, aucun rejeu | décision, §2 |
| série incomplète, série redéfinie, conservation, acteurs | décision, §3 |
| période et fenêtre en paramètres | `docs/decisions/2026-11-25-admission-des-regles.md`, A3 |
| rejeu et instantané identiques | `specs/noyau/application-des-regles.md`, section 3.6 |

## 3. Comportement

### 3.1 Déclaration

Un fichier de règle porte zéro, une ou plusieurs tables `[[series]]` :

| Champ | Contenu | Obligatoire |
| --- | --- | --- |
| `name` | nom local à la règle | oui |
| `fact` | type de fait source avec version ; il figure dans `consumes` | oui |
| `keys` | champs de ce type qui forment la clé, au moins un | oui |
| `value` | champ cumulé | oui |
| `weight` | champ qui pondère la valeur | non |
| `period` | nom d'un paramètre : durée d'une période, en millisecondes du monde | oui |
| `window` | nom d'un paramètre : nombre de périodes lues | oui |
| `incomplete` | `wait` (attendre) ou `partial` (partiel) | oui |

```toml
[[series]]
name = "year_price"
fact = "market.flows.applied@1"
keys = ["station", "good"]
value = "price"
weight = "consumed"
period = "week_ms"
window = "year_weeks"
incomplete = "wait"
```

La déclaration donne trois noms à la règle :

| Nom | Nature | Valeur |
| --- | --- | --- |
| `<name>_amount` | table, lue par `lookup` avec une clé par champ de `keys` | somme de `value` × `weight` ; sans `weight`, somme de `value` |
| `<name>_quantity` | table, de même clé | somme de `weight` ; sans `weight`, nombre de faits |
| `<name>_periods` | valeur simple | nombre de périodes couvertes |

La moyenne pondérée s'écrit dans la règle : `floor_div(lookup(year_price_amount, s, g), max(one, lookup(year_price_quantity, s, g)))`. Deux déclarations de fenêtres différentes sur la même grandeur donnent une tendance.

Une émission cite `<name>_periods` par une étape, non directement.

### 3.2 Identité et partage

L'identité d'une série est : type de fait et version, champs de la clé, champ de valeur, champ de poids, durée de la période. Les déclarations de même identité, dans une ou plusieurs règles ou versions, désignent **une seule série**, quels que soient leurs noms. La série garde la plus longue des fenêtres déclarées ; chaque déclaration lit la sienne.

### 3.3 Périodes

Le temps du monde est découpé en périodes de la durée déclarée, comptées depuis l'instant zéro. Un fait entre dans la période de son tick.

- Série déclarée au tick 0, avant tout fait de son type source : elle est complète depuis la période 0.
- Toute autre série (déclarée plus tard, ou au tick 0 après un fait de ce type) : elle est complète à partir de la période qui suit celle de sa déclaration, même si la déclaration tombe sur une borne.
- Au tick *t*, dans la période *c*, une déclaration de fenêtre *n* lit les périodes *c − n* à *c − 1* qui sont complètes. La période en cours n'est jamais lue.
- Les périodes couvertes sont le nombre de ces périodes, de 0 à *n*, qu'elles contiennent ou non des faits.

La série commence à la déclaration, non à l'entrée en vigueur de la version : une version enregistrée d'avance remplit sa série.

Allonger la plus longue fenêtre ne rend pas les périodes déjà abandonnées : au tick de l'allongement, la série n'est assurée complète qu'à partir de *c − ancienne fenêtre*.

### 3.4 Alimentation et taille

Chaque fait enregistré du type source s'ajoute à la période de son tick, qu'il vienne d'une source, d'un composant ou d'une règle. Un fait refusé n'est pas enregistré et ne compte pas.

À chaque ajout, les périodes de la même clé antérieures à *période du fait − plus longue fenêtre* sont abandonnées. Une clé garde donc au plus une période de plus que la plus longue fenêtre.

Un total qui dépasse l'entier ne refuse jamais le fait : la période de cette clé est marquée, et toute lecture qui la couvre donne `depassement`.

### 3.5 Application d'une règle

Avant d'évaluer une règle, le noyau compte les périodes couvertes de chacune de ses séries.

| `incomplete` | La règle s'applique |
| --- | --- |
| `wait` | si les périodes couvertes égalent la fenêtre |
| `partial` | si au moins une période est couverte |

Si une série ne remplit pas sa condition, la règle ne produit ni fait ni erreur pour ce déclencheur. Les autres règles s'appliquent.

Une clé sans aucun fait dans les périodes lues donne `cle_absente`, sans valeur de repli. Une période vide d'une clé présente compte pour zéro. Les totaux ne sont calculés que pour les clés demandées.

### 3.6 État, instantané, conservation

Les séries font partie de ce que les règles tirent du FactLog : elles entrent dans l'instantané, se restaurent avec lui et se reconstruisent au rejeu complet. La suppression des faits et les réglages de conservation n'y touchent pas. Un monde sans série garde les mêmes octets et les mêmes empreintes qu'avant.

### 3.7 Refus

Le chargeur refuse ce que le fichier seul permet de voir :

| Code | Cas |
| --- | --- |
| `champ_manquant`, `champ_inconnu`, `champ_invalide` | table `[[series]]` non conforme à la section 3.1 |
| `nom_non_declare` | `period` ou `window` n'est pas un paramètre |
| `nom_en_double` | un des trois noms est déjà celui d'une propriété, d'un paramètre, d'une étape ou d'une autre série |
| `serie_type_non_lu` | `fact` ne figure pas dans `consumes` |

Le moteur contrôle le lot, sans supposer le chargeur :

| Code | Cas |
| --- | --- |
| `serie_interdite` | règle de décision d'acteur ou d'information |
| `serie_type_non_lu` | type source absent de `consumes` |
| `champs_non_conformes` | aucune clé, ou champ de clé, de valeur ou de poids absent du type source |
| `serie_parametre` | période ou fenêtre sans paramètre ; période nulle, négative ou non multiple du tick ; fenêtre inférieure à 1 |
| `nom_en_double` | un des trois noms déjà pris dans la règle |
| `nature_incompatible` | table de série hors de `lookup` ou avec un autre nombre de clés ; `<name>_periods` utilisé comme table |

### 3.8 Passé détruit

Un fait **a pu être détruit** quand il est ordinaire et que son âge dépasse la durée de garde, qu'une suppression ait eu lieu ou non.

Au tick *t*, une déclaration réclame les périodes que sa fenêtre lira à l'entrée en vigueur de la version (au tick *t* si elle est déjà en vigueur) et qui précèdent le début de sa série, déjà tenue ou non. Le début d'une série est la première période de la section 3.3 ; pour une fenêtre allongée, celle que la section 3.3 assure.

Exception : une version ne réclame rien de plus quand une version déjà enregistrée de la même règle, d'entrée en vigueur non postérieure, déclare la même série avec une fenêtre au moins égale.

La version est refusée, avec le code `serie_passe_detruit`, si les deux conditions sont réunies :

1. le début de la première période réclamée a un âge qui dépasse la durée de garde ;
2. un fait ordinaire du type source, antérieur à la fin des périodes réclamées, a pu être détruit.

Sans durée de garde, rien n'est refusé. Le noyau note pour cela le tick du premier fait ordinaire de chaque type, dans les seuls mondes qui ont une durée de garde. Le refus ne dépend ni de `incomplete` ni d'une suppression effectuée. Il est provisoire : une stratégie le remplacera au premier cas réel.

## 4. Invariants

- **SE-I1** Une règle lit les sommes exactes des faits enregistrés dans les périodes complètes de sa fenêtre.
- **SE-I2** Les séries ne dépendent que des faits enregistrés : rejeu, instantané et état tenu sont égaux.
- **SE-I3** Instantané, suppression, restauration et réglages de conservation ne changent aucune valeur lue.
- **SE-I4** Une identité donne une seule série.
- **SE-I5** La taille d'une série ne dépend pas de l'âge du monde.
- **SE-I6** Une série incomplète suit le comportement déclaré, sans valeur de repli.
- **SE-I7** Une identité nouvelle part vide ; aucune période abandonnée n'est annoncée couverte.
- **SE-I8** Aucune règle de décision d'acteur ou d'information ne lit une série.
- **SE-I9** Les mêmes appels donnent les mêmes octets de FactLog et le même instantané.
- **SE-I10** Aucune version de règle n'est admise si elle réclame des périodes dont les faits ont pu être détruits.

## 5. Critères d'acceptation

| Id | Exigence | Test | Nature |
| --- | --- | --- | --- |
| SE-T01 | SE-I1 | Sur N suites de ventes et de demandes tirées au hasard, avec et sans poids, chaque valeur lue égale un calcul de référence fait sur les faits. | propriété |
| SE-T02 | SE-I2 | Rejeu complet et rejeu depuis un instantané donnent les mêmes séries que l'état tenu, et le même fait ensuite. | métamorphique |
| SE-T03 | SE-I3 | Un monde qui supprime et restaure, quelle que soit la durée de garde, produit les mêmes valeurs qu'un témoin sans suppression. | métamorphique |
| SE-T04 | SE-I4 | Deux règles de même identité et de fenêtres différentes tiennent une seule série et lisent chacune la leur. | propriété |
| SE-T05 | SE-I5 | Sur des mondes d'âges différents, le nombre de périodes gardées par clé ne dépasse pas la fenêtre plus une. | propriété |
| SE-T06 | SE-I6 | `wait` ne produit rien avant la fenêtre pleine ; `partial` produit dès une période, avec le nombre couvert ; une clé absente donne `cle_absente`. | négatif |
| SE-T07 | SE-I7 | Identité changée, fenêtre allongée et version enregistrée d'avance couvrent les périodes de la section 3.3. | propriété |
| SE-T08 | SE-I8, §3.7 | Chaque refus du moteur laisse le FactLog inchangé. | négatif |
| SE-T09 | §3.7 | Chaque refus du chargeur ; un fichier conforme donne la déclaration attendue. | négatif, exemple |
| SE-T10 | §3.4 | Un total trop grand donne `depassement` à la lecture et disparaît avec sa période. | négatif |
| SE-T11 | SE-I9, noyau | Même suite d'appels : mêmes octets de FactLog et même empreinte d'instantané. | métamorphique |
| SE-T12 | non-régression | Les tests et scénarios existants passent ; les empreintes de référence sont inchangées. | non-régression |
| SE-T13 | SE-I10, §3.8 | Aux bornes de la durée de garde, au tick près : refus, FactLog inchangé et même réponse qu'un monde qui supprime ; admission pour une fenêtre courte, un type sans fait, une sorte conservée, une version suivante d'une règle qui déclare déjà la série (non une autre règle), une version enregistrée assez tôt et un monde sans durée de garde. | négatif |

SE-T01 à T08, T10, T11 et T13 : `crates/kernel/tests/rule_series.rs`. SE-T09 : `crates/rule_loader/tests/series.rs`. SE-T12 : la suite existante, `live_state_reference.rs` en premier.

## 6. Cas limites

| Situation | Comportement | Critère |
| --- | --- | --- |
| fait source et demande au même tick | le fait est dans la période en cours, non lue | SE-T01 |
| déclaration en cours de partie sur une borne de période | cette période n'est pas couverte | SE-T07 |
| déclaration au tick 0 après un fait du type source | la période 0 n'est pas couverte | SE-T07 |
| deux déclarations de même identité dans une règle | admises, une seule série | SE-T04 |
| clé muette plus longtemps que la fenêtre | `cle_absente` | SE-T06 |
| règle remplacée par une version sans série | la série reste alimentée | question ouverte de la décision |
| monde ancien, fenêtre plus longue que la durée de garde, version applicable aussitôt | `serie_passe_detruit` | SE-T13 |

## 7. Questions ouvertes

Celles de la section 7 de la décision. Aucune ne bloque ce composant.

Choix techniques tranchés par Claude et signalés : les séries sont tenues dans le registre des règles du noyau ; les totaux sont des entiers sur 64 bits ; les types des faits enregistrés au tick 0, utiles à la seule section 3.3, restent hors des octets canoniques (aucun effet après un instantané, qui clôt son tick) ; aucune bibliothèque nouvelle.

## 8. Sources

Aucune : composant technique, sans règle de jeu.
