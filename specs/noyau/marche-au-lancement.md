# Composant : marché de départ au lancement

- Statut : validée par JF le 2026-11-27 (questions fermées : table des motifs comptables ; seules les règles du marché entrent au lancement)
- Date : 2026-11-27
- Porte visée : G2 (préalable à la version 2 de l'outil d'observation)
- Décision servie : `docs/decisions/2026-11-27-marche-de-depart-a-l-amorcage.md` (proposée)
- Suppose : `specs/noyau/marche-de-station.md`, `specs/noyau/application-des-regles.md`, `specs/noyau/stockage-du-monde-postgresql.md`

## 1. Objet

Faire entrer au lancement le marché de la station B1 dans le noyau de production, avec le reste du monde, et ouvrir à ce noyau l'avance du temps pour que le marché évolue.

Hors périmètre : courbes (spécification suivante), changement de production en cours de partie, ouverture d'une station en cours de partie, achats et ventes, horloge périodique du serveur.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| aucune donnée du monde dans le code | `CLAUDE.md` | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| A2 entiers et conservation | architecture §8 | `specs/noyau/conservation.md` |
| A12 aucune chaîne affichable | architecture | `docs/decisions/2026-11-20-internationalisation.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | `data/catalogue/bien.json` | les biens |
| entrée | `data/catalogue/motif_comptable.json` | les motifs de création et de destruction de quantités |
| entrée | `data/catalogue/regle_active.json` | les règles qui entrent au lancement : clé et version |
| entrée | `data/monde-reference/ligne_de_marche.json` | les lignes de marché de départ |
| entrée | `regles/*.toml`, `schemas/facts/` | texte des règles et types de faits, lus dans le dépôt quelle que soit l'origine des données |
| sortie | FactLog au tick 0 | motifs, biens, types de faits, règles, lignes de marché, après les définitions et créations actuelles |

La vue `specs/noyau/mcd/9-marche.mcd` reçoit les entités MOTIF_COMPTABLE (identifiant, désignation, sens ajouté par `specs/noyau/cohortes.md`, section 3.6) et RÈGLE_ACTIVE (clé de la règle, version).

### 3.1 Données de départ

Statut de toutes les valeurs : CHOIX FICTIF, sans source ; ce sont celles des scénarios du marché, sauf les productions et les métaux (`docs/decisions/2026-11-28-colonie-agricole-et-metaux.md`, section 3). Simplifications provisoires : production constante (remplacée par une règle de production), consommation de référence fixée en donnée (remplacée par les cohortes, A3 ; pour les métaux, par la consommation de l'industrie et du bâtiment).

Biens (unité : le kilogramme, libellé `unit.kilogram`) :

| Identifiant | Code | Désignation |
| --- | --- | --- |
| `textile` | 1 | `good.textile` |
| `sugar` | 2 | `good.sugar` |
| `metal` | 3 | `good.metal` |

Lignes de la station B1 (lieu 1) :

| Champ | Textile | Sucre | Métaux |
| --- | --- | --- | --- |
| identifiant | 31 | 32 | 75 |
| stock initial (kg) | 228 000 | 228 000 | 228 000 |
| prix initial (millièmes de crédit par kg) | 15 000 | 15 000 | 15 000 |
| production par période (kg) | 0 | 0 | 171 000 |
| consommation de référence (kg) | 57 000 | 57 000 | 57 000 |
| prix de référence | 15 000 | 15 000 | 15 000 |
| sensibilité de la consommation (pour mille) | 500 | 500 | 500 |
| couverture (périodes) | 4 | 4 | 4 |
| sensibilité du prix (pour mille) | 100 | 300 | 100 |
| durée de période (ms du monde) | 604 800 000 | 604 800 000 | 604 800 000 |
| première échéance (ms du monde) | 604 800 000 | 604 800 000 | 604 800 000 |

Les lignes de la colonie des Serres d'Utopia (lieu 42, identifiants 72 à 74) : `specs/noyau/colonie-et-navette.md`. Motifs comptables : `market.initial_stock`, `market.production`, `market.consumption`.

Règles actives : `station_demand` version 1, `station_price` version 1 ; puis `cohort_departure` version 1, ajoutée par JF le 2026-11-27 (`specs/regles/depart-pour-privation.md`) ; les règles ajoutées ensuite figurent dans la table, avec leur spécification (`specs/regles/`).

### 3.2 Faits d'amorçage

Deux faits de définition nouveaux, en version 1, avec leur schéma :

| Type | Champs |
| --- | --- |
| `ledger.reason.defined` | motif comptable, désignation, sens (création ou destruction), motif de création |
| `market.good.defined` | code, désignation, unité, motif de création |

Comme toute définition du catalogue, ces deux faits portent le motif de création du chargement (`docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md`, point 6 : le motif d'amorçage est réservé aux motifs de création).

Les types de faits, les règles et les lignes empruntent les faits existants (`fact_type.defined`, `rule.defined` sous leurs noms du noyau, et `market.line.declared`).

Ordre : définitions actuelles ; motifs comptables ; biens ; types de faits et règles, en un seul lot ; définitions de conservation (ajoutées le 2026-11-28, `specs/noyau/suppression-des-faits.md`, section 3.3) ; créations actuelles ; lignes de marché par identifiant croissant.

### 3.3 Ce que le chargeur transmet

- Les règles désignées par la table des règles actives, dans l'ordre de ses lignes : chacune est lue dans `regles/<clé>.toml`, dont la clé et la version doivent être celles de la ligne.
- Les types de faits que ces règles lisent ou émettent, et ceux du composant de marché, dont le noyau publie la liste.
- Une ligne par ligne de la table : la station est `tenir_marche`, le bien le code du bien désigné par `porter_sur_bien`.

Le chargeur ne contient ni nom de règle, ni bien, ni motif. Une règle présente dans `regles/` et absente de la table n'entre pas dans le monde.

### 3.4 Amorçage du noyau

Le point d'entrée d'amorçage admet en plus les quatre familles ci-dessus, au tick 0 seulement. Le lot des types et des règles passe le contrôle d'admission existant. Une ligne passe les contrôles du composant (`specs/noyau/marche-de-station.md`, section 3.1). Le registre des motifs comptables se déduit des faits `ledger.reason.defined`. Tout refus annule le lancement entier.

| Code de refus | Cas |
| --- | --- |
| `ledger_reason_exists` | motif comptable défini deux fois |
| `market_good_exists` | code de bien défini deux fois |
| `market_unknown_good` | ligne d'un bien non défini |
| `market_unknown_station` | station qui n'est pas un lieu créé |
| `market_incomplete_line` | attribut de ligne absent (refus du chargeur) |
| `world_rule_unavailable` | règle active sans fichier lisible, ou dont la clé ou la version diffèrent (refus du chargeur) |

Les autres refus sont ceux de l'admission des règles, du chargeur de règles et du composant.

### 3.5 Avance du temps

`advance_to(tick)` devient une fonction de production du noyau. Elle traite chaque échéance atteinte, dans l'ordre, chacune à son tick, et n'enregistre que les faits que le composant et les règles produisent. Toute intention soumise à un tick traite d'abord les échéances atteintes. Un tick antérieur au dernier fait est refusé. Les échecs de règle et les refus sont rendus à l'appelant.

Le garde d'écriture du noyau admet `advance_to` en troisième écriture publique, avec l'amorçage et la soumission d'intention. Le 2026-12-22, JF valide une quatrième entrée strictement limitée à `materialize_place_layout` : le moteur peut enregistrer une seule fois le plan effectif d'un lieu connu qui n'en possède pas encore, notamment dans une ancienne sauvegarde. Le serveur fournit un plan validé et sa version de générateur ; le noyau traite les échéances puis inscrit `place.layout.materialized`. Un lieu inconnu ou déjà matérialisé est refusé sans écrire de fait. Le plan est fixe et conservé au rejeu, suivant `2026-11-20-generation-des-lieux.md`. L'écriture d'un fait source (`market.production.set`, ligne en cours de partie) reste réservée aux tests.

Le serveur ne change pas : ses échéances sont traitées à la soumission suivante, avec le même résultat qu'une avance régulière (MS-I6).

### 3.6 Précisions apportées par le code (2026-11-27)

- L'écriture d'un lot de types et de règles en cours de partie était publique et échappait au garde d'écriture ; elle est réservée aux tests.
- Des types et des règles qui se suivent dans l'amorçage forment un lot d'admission.
- Les contrôles « station créée » et « bien défini » portent sur les lignes de l'amorçage.
- Un schéma de type de fait absent arrête le chargement (`world.unreadable`, fichier nommé) ; un refus du chargeur de règles garde son code.
- Dans l'outil d'observation, les faits d'une échéance traitée à la soumission d'une intention figurent dans l'élément de cette intention, dans l'ordre du FactLog. Traité par la version 2 de l'outil (`specs/noyau/outil-observation-courbes.md`).

## 4. Invariants

- **ML-I1** Le FactLog seul redonne motifs, biens, règles et marché.
- **ML-I2** Mêmes données, mêmes octets de FactLog, depuis la base ou les fichiers.
- **ML-I3** Un lancement refusé ne produit aucun noyau.
- **ML-I4** En production, aucun appelant ne choisit le contenu d'un fait de marché après l'amorçage.
- **ML-I5** Aucun nom de règle, de bien ou de motif de la section 3.1 dans le code hors tests, sauf les motifs que le composant de marché emploie déjà.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| ML-T01 | section 3.2 | Le monde de référence se charge avec trois biens, les règles actives et six lignes, dans l'ordre décrit. | exemple |
| ML-T02 | section 3.5 | Après 52 périodes du monde de référence, démographie comprise, le prix du textile vaut 15 012 et celui du sucre 15 012 (JF, 2026-11-28). | exemple |
| ML-T03 | ML-I1 | Le rejeu du FactLog après avance donne le même état de marché. | métamorphique |
| ML-T04 | ML-I2 | Deux chargements et la même avance donnent les mêmes octets ; la base et les fichiers aussi. | propriété |
| ML-T05 | section 3.4 | Chaque code de refus est obtenu et aucun noyau n'est produit. | négatif |
| ML-T06 | ML-I4 | Le garde d'écriture n'admet que les quatre entrées de la section 3.5 ; l'amorçage refuse tout autre fait de marché. La matérialisation refuse un lieu inconnu ou déjà doté d'un plan et le plan enregistré survit au rejeu. | négatif |
| ML-T07 | section 3.5 | Une intention soumise après une échéance enregistre d'abord les faits de l'échéance. | exemple |

## 6. Cas limites

- Aucune ligne de marché : le monde se charge, l'avance n'enregistre rien.
- Avance à un tick sans échéance : rien.
- Avance de dix ans en une fois : toutes les échéances.

## 7. Questions ouvertes

- Le composant de marché emploie la durée de tick par défaut du noyau ; la durée de tick écrite en données n'est pas transmise au noyau. Elles sont égales aujourd'hui ; à traiter avant toute autre durée.

## 8. Sources

Aucune : composant technique. Les sources des règles sont dans leurs spécifications.
