# Décision : durée de conservation des faits et accès du joueur

- **Date** : 2026-11-27
- **Statut** : acceptée
- **Modifie** : `2026-11-20-format-des-faits.md` §4.4 (archivage sans suppression)
- **Modifie aussi** : `2026-11-25-granularite-et-forme-des-faits.md` §4 (proposée : « sans suppression »)
- **Touche** : `2026-11-24-support-du-journal-postgresql.md` (proposée : la base ne reçoit que des ajouts)
- **Complète** : `2026-11-21-acces-interfaces-topologie.md`
- **Origine** : demande et réponses de JF du 2026-11-27 ; rédaction de Claude

## 1. Contexte

Le FactLog grossit avec l'âge du monde. Sous des hypothèses de charge non mesurées (de 60 faits par station et par semaine du monde, 23 par vaisseau, 50 par organisation, environ 1,1 Ko par fait en mémoire), 200 stations, 2 000 vaisseaux et 200 organisations donnent environ 68 000 faits par semaine du monde, soit environ 85 millions par année réelle (24 années du monde) et 1,6 million sur 7 jours réels. Les calculs du moteur n'ont besoin que de l'état courant.

## 2. Décision (choix de JF) : conservation

1. Les calculs utilisent l'**état courant**, non l'histoire.
2. Les **anciens faits ordinaires sont supprimés**. Les faits récents sont gardés **7 jours réels**.
3. Des **résumés par semaine** du monde sont gardés **52 semaines** du monde.
4. La **mémoire du monde** est gardée avec une **durée par sorte**, réglable.

## 3. Décision (choix de JF) : accès du joueur

Le joueur accède à ce que son personnage peut savoir. Toute sorte d'information peut être désactivée ou réactivée.

| Information | Accès |
| --- | --- |
| entourage et vaisseau du personnage | ce que montrent ses sens et ses capteurs |
| activité des autres | selon l'équipement à bord et le robot. Le robot lit les données du monde et n'en informe son commandant que s'il a accès à l'information |
| prix d'un marché | affichés sur place, et à distance par le réseau, avec son délai |
| stocks | devinés d'après des indices ; exacts pour le titulaire du poste ou par un accès forcé |
| réglages d'accès et de conservation | modifiables par l'**administrateur**, en partie |

Une information distante ne s'obtient que par un chemin d'interfaces reliées, avec les délais du monde (décision acceptée, inchangée).

## 4. Propositions de Claude, à confirmer

JF n'a pas été interrogé sur ces points, ou n'y a pas répondu.

1. Un fait ordinaire n'est supprimé qu'**après un instantané vérifié** qui le couvre.
2. La mémoire du monde comprend : les actes des personnages, les transactions, le Logbook et les événements notables. Au départ, chaque sorte est gardée sans limite, Logbook compris.
3. Chaque sorte d'information a **deux réglages en données**, l'accès et la conservation. L'administrateur les change en cours de partie, et chaque changement est un acte d'administration enregistré.
4. Désactiver un accès est réversible. Désactiver une conservation ne vaut que pour la suite : un fait supprimé ne revient pas.
5. Aucun réglage ne change un calcul du moteur.
6. Restent accessibles et conservés : les actes, l'argent, les contrats et les messages du personnage. Les comptes d'une organisation vont au titulaire du poste. Jamais accessibles : les données des cohortes et la vérité du moteur.
7. Loin de tout témoin, mêmes règles avec un enregistrement plus grossier, dont le détail se recalcule depuis un instantané.

## 5. Ce que cela change aux décisions antérieures

| Avant | Après |
| --- | --- |
| les faits antérieurs à l'instantané sont déplacés en stockage froid et gardés pour l'audit et la chronique | les faits ordinaires anciens sont supprimés ; restent les résumés et la mémoire du monde |
| rejeu complet depuis le premier fait | rejeu depuis un instantané ; le rejeu complet ne vaut que pour un monde dont rien n'a été supprimé |
| chaîne d'empreintes vérifiable depuis l'en-tête | vérifiable depuis un point de contrôle ; la forme de la chaîne entre faits gardés est à spécifier |

## 6. Conséquences

| Avantage | Coût ou piège |
| --- | --- |
| le volume des faits ordinaires cesse de croître avec l'âge du monde | ce qui est supprimé ne peut plus être enquêté, audité ni raconté |
| démarrage depuis un instantané, sans relire l'histoire | une erreur de calcul découverte après suppression ne se rejoue plus |
| accès réglable sans toucher aux règles | un instantané faux et accepté devient la seule vérité |

À réviser avant tout code de suppression, avec la validation de JF :

- `specs/noyau/journal-et-instantanes.md` : JI-I1 (« un fait inscrit n'est jamais modifié ni supprimé ») et JI-T03 ;
- `specs/noyau/squelette-protocole.md` §3 : la mémoire des intentions traitées est le FactLog (décision de JF du 2026-11-22). Un fait supprimé rendrait un renvoi d'intention inconnu, donc exécuté une seconde fois ;
- les consultations qui relisent le FactLog (position, droits, Logbook).

## 7. Questions ouvertes

- Liste des événements notables.
- Contenu d'un résumé hebdomadaire.
- Ce que l'administrateur ne peut pas changer.

Aucun code n'est écrit par cette décision.

## 8. Réponses de JF du 2026-11-27 (questions fermées, après la rédaction)

| Point | Réponse |
| --- | --- |
| §4.2, mémoire du monde | confirmé : actes des personnages, transactions d'argent, Logbook et événements notables, sans limite de durée |
| §7, événements notables | les départs pour privation ; la liste est en données |
| §4.1, suppression | confirmé : seulement après un instantané vérifié |
| découpage | la suppression d'abord ; résumés par semaine et réglages d'accès dans des spécifications suivantes, avant tout monde durable |

| acte d'un personnage | tout fait produit directement par une intention |
| définitions de départ | faits ordinaires, supprimés comme les autres |
| acceptation | JF accepte la décision (choix « Valider, accepter, coder ») |

Les points §4.3, §4.6 et §4.7 et les deux autres points du §7 n'ont pas été discutés un à un : ils sont à confirmer avec leur spécification. Mise en œuvre de la suppression : `specs/noyau/suppression-des-faits.md`.

