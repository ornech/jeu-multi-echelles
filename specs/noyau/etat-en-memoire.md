# Composant du noyau : état courant en mémoire

- Statut : validée par JF le 2026-11-27 ; §3.4 et EM-T08 corrigés le même jour pendant le code (Claude, à confirmer)
- Date : 2026-11-27
- Porte visée : G3 (préalable au transport de marchandises)
- Suppose : `specs/noyau/journal-et-instantanes.md`, `specs/noyau/marche-de-station.md`, `specs/noyau/cohortes.md`, `specs/noyau/application-des-regles.md`
- Scénarios : aucun `.feature` ; aucun comportement nouveau, des tests Rust seulement

## 1. Objet

Le noyau relit aujourd'hui tout le FactLog pour reconstruire marché, population, catalogue et règles, puis pour valider une intention ou répondre à une consultation. Son temps de calcul croît donc avec l'âge du monde.

Ce composant fait tenir au noyau un **état courant** : tout ce qu'il déduit des faits, mis à jour à chaque fait inscrit, sans relecture. Il ajoute des **index** pour ne consulter que les lignes et les cohortes concernées. **Rien de ce que le jeu produit ne change.**

Ordres de grandeur, mesurés le 2026-11-27 sur un prototype jetable (non conservé dans le dépôt, Intel Core i5-11400H), en temps de calcul par semaine du monde :

| Monde | Code actuel | Prototype |
| --- | --- | --- |
| 1 station, âge 1 an | 0,30 ms | 0,11 ms |
| 1 station, âge 10 ans | 2,9 ms | 0,10 ms |
| 10 stations, âge 2 ans | 23 ms | 0,9 ms |
| 100 stations, 8 biens, 4 catégories, âge d'environ 2 mois | 1 950 ms | 29 ms |

Les FactLogs produits étaient identiques sur huit mondes comparés. Le prototype ne traitait que l'avance du temps et le chargement : intentions et consultations n'ont été ni optimisées ni mesurées. Ces valeurs ne sont pas des critères d'acceptation.

Hors périmètre : instantanés du noyau, suppression des anciens faits (`docs/decisions/2026-11-27-faits-conserves-et-acces-du-joueur.md`, proposée ; seconde spécification), stockage durable, calcul parallèle des régions, étalement des échéances, copie des tables de règles à chaque application d'une règle (coût lié au nombre de clés, non à l'âge), observateur et autres lecteurs du FactLog extérieurs au noyau.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| le FactLog n'est lu que pour reconstruire ou rejouer | architecture §16 | `docs/decisions/2026-11-20-format-des-faits.md` (§4, point 3) |
| l'état du monde vit en mémoire dans le noyau | - | `docs/decisions/2026-11-24-support-du-journal-postgresql.md` (§2, proposée) |
| A6 journal et rejeu, inchangés | architecture §5 | `specs/noyau/journal-et-instantanes.md` |
| la mémoire des intentions traitées est le FactLog | `specs/noyau/squelette-protocole.md` §3 | décision de JF du 2026-11-22 |

L'état courant est déduit du FactLog et d'aucune autre source : la dernière exigence reste tenue.

## 3. Entrées et sorties

Aucune entrée, aucune sortie, aucun fait et aucun refus nouveaux. L'interface publique du noyau ne change pas, hors le support de test de la section 5.

### 3.1 Contenu de l'état courant

| Partie | Contenu | Remplace |
| --- | --- | --- |
| catalogue | définitions enregistrées | reconstruction à chaque validation et à chaque échéance |
| entités | genre, nom, lieu, liens de création (droits d'un Logbook, vaisseau de l'original, robot, compte, amarrage), version installée | parcours du FactLog à chaque consultation |
| marché | lignes | reconstruction à chaque écriture |
| population | organisations, pouvoirs, catégories, cohortes et leurs suites en cours | reconstruction à chaque écriture |
| règles | types de faits, règles, tables | reconstruction à chaque échéance, fait source et admission |
| intentions | identifiant d'intention vers le fait produit | parcours du FactLog |
| Logbooks | entrées de chaque Logbook, dans l'ordre d'inscription | parcours du FactLog |

Seules les intentions et les entrées de Logbook grossissent avec l'âge du monde, d'une donnée par intention ou par entrée.

### 3.2 Opérations concernées

Chacune lit aujourd'hui tout le FactLog et lira l'état courant :

| Opération | Lecture à supprimer |
| --- | --- |
| amorçage | validateurs des définitions, des créations, de la population et des lignes de marché ; admission des types et des règles |
| avance du temps | marché, population, règles, motifs, recherche du fait déclencheur |
| soumission d'une intention | échéances, puis droits, lieu, catalogue, entités |
| statut d'une intention | recherche par identifiant d'intention |
| personnage contrôlé par un compte | recherche de l'attribution |
| lieu, Logbook d'un vaisseau, robot de service, loyauté, amarrage | recherche dans les faits de création |
| position et lecture d'un Logbook | droits, lieu, noms, entrées |
| spécification d'une mine | catalogue |
| réaction du robot | liens, version installée, catalogue, validation de l'entrée |
| écritures du support de test | les mêmes validateurs |

Chaque consultation garde sa règle de choix actuelle quand plusieurs faits répondent (le premier inscrit, ou le dernier pour la version installée et pour toute valeur qu'un fait ultérieur remplace).

### 3.3 Index

| Index | Question à laquelle il répond |
| --- | --- |
| échéances des lignes | quelle est la prochaine échéance atteinte (instant, puis station, puis bien) ? |
| lignes en attente | quelle ligne attend la réponse au fait désigné ? |
| cohortes par station | quelles cohortes sont dans cette station ? |
| évaluations en attente | quelle cohorte attend la réponse au fait désigné ? |

Un index est une donnée dérivée : il n'entre ni dans la forme canonique du marché et de la population, ni dans leur empreinte d'état.

Pendant l'application des règles, un fait qui doit être refusé ou accepté se juge sur les seules lignes qu'il touche, sans copier tout le marché.

### 3.4 Contrôles de population

Aujourd'hui, chaque fait de population est essayé sur une copie de toute la population, puis trois contrôles parcourent toutes les stations : demandes représentables, paramètres de départ complets, échéances communes. Ils ne porteront que sur les stations que le fait peut modifier, dans le même ordre, avec les mêmes codes de refus, l'état restant inchangé sur un refus.

Une station dont les échéances ont changé depuis son dernier contrôle (ligne ouverte ou échéance passée) est contrôlée au fait de population suivant, même s'il ne la modifie pas : c'est le refus que le code actuel produit lorsqu'une station consomme deux biens de périodes différentes, d'abord à la même échéance.

## 4. Invariants

- **EM-I1** Comportement inchangé : une même suite d'appels donne le même FactLog octet par octet, les mêmes réponses et les mêmes refus, avec les mêmes codes.
- **EM-I2** Après tout appel, réussi, refusé ou en échec, l'état courant est égal à celui que donne le rejeu des faits du FactLog. Un échec au milieu d'une suite d'écritures laisse un état qui correspond aux faits effectivement inscrits.
- **EM-I3** Un seul chemin de mise à jour : tout fait inscrit, quel que soit le point d'entrée, met l'état à jour ; rien d'autre ne le modifie.
- **EM-I4** L'état courant n'est ni enregistré, ni transmis, ni ajouté au format des faits. Le FactLog reste la seule source.
- **EM-I5** Aucun appel du noyau ne relit un fait déjà pris en compte, hors les faits qu'il rend à l'appelant (une entrée de Logbook rendue, le fait d'une intention).
- **EM-I6** Chaque index est égal à celui qu'on reconstruit depuis les données qu'il indexe.
- **EM-I7** L'ordre de traitement ne dépend d'aucune structure à ordre variable.
- **EM-I8** Une règle lit les mêmes tables qu'aujourd'hui : un fait entre dans les tables après la réaction qu'il déclenche.

## 5. Critères d'acceptation

Un support de test, absent de la production, compte les faits que le noyau relit, compare l'état courant au rejeu et provoque un échec d'écriture au milieu d'une suite.

| Id | Exigence | Test | Nature |
| --- | --- | --- | --- |
| EM-T01 | EM-I1 | Les empreintes de tête de plusieurs mondes (une et plusieurs stations, départs, naissances, intentions, réaction du robot), figées avec le code actuel **avant** toute modification, sont retrouvées après. | métamorphique |
| EM-T02 | EM-I1 | Tous les tests et scénarios existants passent sans modification. | non-régression |
| EM-T03 | EM-I2, EM-I3 | Pour N suites tirées au hasard d'écritures acceptées et refusées, par tous les points d'entrée, l'état courant égale le rejeu après chaque appel. | propriété |
| EM-T04 | EM-I2 | Un échec provoqué au milieu d'une avance du temps et d'une application de règles laisse un état égal au rejeu ; l'appel suivant donne les mêmes faits que sur un noyau reconstruit. | négatif |
| EM-T05 | EM-I5 | Pour chaque opération de la section 3.2, le nombre de faits relus est le même sur un monde d'une semaine et sur un monde de 52 semaines : zéro, ou le nombre de faits rendus. | propriété |
| EM-T06 | EM-I6 | Pour N suites tirées au hasard, chaque index égale sa reconstruction. | propriété |
| EM-T07 | EM-I4 | La forme canonique et l'empreinte d'état du marché et de la population sont celles du code actuel. | métamorphique |
| EM-T08 | EM-I1, §3.4 | Chaque refus de population garde son code, y compris celui d'une station dont les échéances se sont écartées depuis son dernier contrôle, rendu au fait de population suivant. | négatif |
| EM-T09 | EM-I8 | Un fait source qui alimente une table et déclenche une règle qui la lit donne la même production qu'aujourd'hui. | propriété |
| EM-T10 | noyau, EM-I7 | Même racine de hasard et mêmes appels : même FactLog. | métamorphique |

Contrôle de coût, sans seuil : le temps par semaine du monde et le temps de chargement des mondes de la section 1 sont mesurés avant et après, et rapportés à JF.

## 6. Cas limites

| Cas | Comportement attendu |
| --- | --- |
| monde sans fait, station sans cohorte, monde sans marché | comme aujourd'hui |
| amorçage refusé à un fait | aucun noyau rendu, même erreur et même position |
| tick antérieur au dernier fait | refus, état inchangé |
| intention refusée après des échéances traitées | les faits des échéances restent et l'état en tient compte ; aucun fait d'intention |
| intention renvoyée avec le même identifiant | reconnue par l'index, sur le premier fait qui la porte |
| lecture d'un Logbook par un autre que le détenteur | même refus que le Logbook existe ou non |
| fait que le marché refuse pendant une application de règles | ni inscrit, ni appliqué ; les suivants se jugent sur les précédents acceptés |
| plusieurs échéances au même instant | ordre par station puis par bien |
| copie d'un noyau | la copie a son propre état ; écrire dans l'une ne change pas l'autre |

## 7. Questions ouvertes

Aucune question de règle de jeu ni de valeur du monde. Renvoyé à la seconde spécification : état contenu dans un instantané, suppression des anciens faits, mémoire des intentions après suppression.

Choix techniques (tranchés par Claude, signalés) : l'état est tenu par le noyau lui-même ; le coût se vérifie en comptant les faits relus, non en chronométrant ; aucune bibliothèque nouvelle.

Mémoire : l'état s'ajoute au FactLog, qui reste en mémoire tant que la suppression n'est pas faite. Le gain porte sur le temps de calcul, non sur la mémoire.

## 8. Sources

Aucune : composant technique, sans règle de jeu.
