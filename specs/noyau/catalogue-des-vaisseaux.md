# Composant : catalogue des vaisseaux (types, systèmes, modules)

- Statut : points tranchés par JF le 2026-11-25 ; décisions associées acceptées le 2026-11-25
- Date : 2026-11-25
- Porte visée : phase 2 (fondations des règles)
- Origine : décisions de JF du 2026-11-25 ; `2026-11-25-standardisation-des-modules.md` et `2026-11-25-valeurs-de-catalogue-sans-source.md` (acceptées) ; complète `specs/noyau/catalogue-du-monde.md`

## 1. Objet

Première brique d'un mécanisme de catalogue **générique** : il dit ce qu'est un objet catalogué, quelles propriétés son type déclare et comment un objet se compose d'autres. Les vaisseaux en sont le seul exemple traité. Lieux, robots, organisations et marchandises suivront sur le même mécanisme, dans des spécifications séparées.

Portée : **classes seulement** (la fiche du catalogue). Aucun vaisseau concret en jeu : ni numéro de coque, ni état d'usure, ni identité modifiable. La section 6 liste ce que l'instance exigera de la classe. Aucune règle de jeu ici : le catalogue donne aux règles des objets à viser.

## 2. Concepts

| Terme | Sens |
| --- | --- |
| classe de vaisseau | fiche d'un vaisseau en général (`light_freighter`) : désignation, systèmes prévus, propriétés déclarées |
| système prévu | ligne de la définition d'une classe : une catégorie de système (propulsion, énergie, soute…) et les modules qu'elle emporte, avec quantité |
| module de vaisseau | équipement interchangeable monté sur un vaisseau. Chaque module (`fusion_reactor`, `thruster`, `hull`…) est décrit par sa fiche |
| propriété déclarée | caractéristique qu'un type déclare avoir (masse, poussée, capacité de soute), avec unité, statut et source facultative |
| propriété calculée | caractéristique du tout, déduite de celles de ses parties ; jamais stockée |
| catégorie | étiquette d'une classe de vaisseau, utilisable par une règle pour viser une classe d'objets |

Le vaisseau est composé en **deux niveaux fixes** : vaisseau → système → module. Un module est indivisible : le réacteur est une pièce, son usure et son remplacement se traitent à son échelle. Pas de récursion, donc aucun cycle possible.

## 3. Mécanisme générique

1. Un **type** a un identifiant, une désignation (clé de libellé, A12), des catégories et des propriétés déclarées.
2. Un type **composé** liste des parties : un type partie et une quantité entière. Pour un vaisseau, les parties sont les systèmes prévus, qui portent eux-mêmes des modules.
3. Une **propriété déclarée** a : un nom, une unité, un entier ou une virgule fixe (jamais un flottant), un statut obligatoire, une source facultative.
4. Une **propriété calculée** déclare une seule fonction d'agrégation sur ses parties : somme, minimum ou maximum. Poussée totale = somme des poussées des modules de propulsion ; masse à vide = somme des masses. La valeur est recalculée à la lecture à partir des parties.
5. Un type, une propriété ou une partie entre dans le monde par un **fait de définition** (voir `catalogue-du-monde.md`, section 4) ; le noyau ne lit aucun fichier. Les modules et les classes de vaisseau sont décrits par des fiches (`specs/noyau/fiches-de-catalogue.md`) ; le format et le stockage des autres définitions restent à décider par JF.

## 4. Ce que le catalogue des vaisseaux dit

- **Compatibilité** : tout exemplaire d'un module est compatible avec tout vaisseau dont un système prévoit sa catégorie (standardisation, décision acceptée). Pas d'emplacement typé.
- **Cohérence de catégorie** : la catégorie d'un module égale celle du système prévu qui l'emporte (contrainte déjà notée dans `catalogue-du-monde.md`, section 2).
- **Viabilité** : standardisé ne veut pas dire viable. Qu'un vaisseau ne puisse pas porter, alimenter ou refroidir une combinaison est le rôle d'une règle d'admissibilité sur des propriétés calculées, jamais du catalogue.
- **Valeurs** : chaque valeur de propriété porte un statut. Sans source, elle est DÉCISION DE CONCEPTION ou CHOIX FICTIF (décision acceptée). Aucune valeur n'est fixée par cette spécification.

## 5. Scénarios d'acceptation visés

À écrire en Gherkin après validation de cette spécification. Aucun `.feature` n'est créé avant.

1. Le chargement d'une classe de vaisseau dont une partie cite un module absent du catalogue est refusé.
2. Le chargement d'une propriété sans statut est refusé ; sans source avec le statut DÉCISION DE CONCEPTION, il est accepté.
3. La poussée totale d'un vaisseau est la somme des poussées de ses modules ; remplacer un module dans la définition change le total sans autre écriture.
4. Une propriété calculée n'existe pas dans les faits de définition : elle ne peut pas être écrite.
5. La catégorie d'un module diffère de celle de son système prévu : refus.
6. Une propriété déclarée en flottant est refusée.
7. Deux chargements du même catalogue donnent les mêmes valeurs calculées (déterminisme).

## 6. Ce que l'instance exigera de la classe

Notés pour ne pas les perdre, non spécifiés ici : une instance se crée depuis une classe à un tick donné ; une mise à jour de la classe ne change pas les instances existantes (`catalogue-du-monde.md`, section 3) ; remplacer un module est un fait explicite sur l'instance ; l'identité permanente et l'identité modifiable (décision *identité du vaisseau*) n'appartiennent pas au type.

## 7. Points tranchés par JF (2026-11-25)

1. **Vocabulaire** : « module de vaisseau », `VesselModule`, ajouté au glossaire. Toujours qualifié (de vaisseau, de lieu), car `PlaceModule` existe. Chaque module est décrit par sa fiche.
2. **Agrégation** : somme, minimum, maximum. Toute autre fonction exige une décision et un test.
3. **Sources** : source facultative, statut obligatoire, pour les valeurs de catalogue seulement.
4. **Premières propriétés** : à la demande, quand une règle en réclame une.
