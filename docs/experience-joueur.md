# Expérience du joueur

Mise à jour : 2026-11-20 · Statut : **en cadrage** (phase 0)

La simulation fournit les conséquences ; ce document définit les décisions du joueur et la manière dont il agit sur le monde. Chaque question indique les options, une recommandation et son statut. Une décision prise est enregistrée dans `docs/decisions/`, puis son statut est mis à jour ici.

Références : celles marquées « à vérifier » viennent de la littérature connue et n'ont pas été rouvertes ; le sous-agent `verificateur-sources` doit les contrôler avant toute spécification qui s'appuie dessus.

---

## 1. Le rôle du joueur

### 1.1 Que contrôle le joueur ?

- **Options** : un personnage incarné ; une organisation directement.
- **Recommandation** : un personnage incarné. Cohérent avec le modèle vérité / croyances : le joueur ne sait que ce que son personnage sait. C'est ce qui rend l'enquête, le secret et la trahison jouables.
- **Statut** : décidé : personnage incarné (`docs/decisions/2026-11-20-role-du-joueur.md`) ; un seul personnage, changement uniquement par transmission du journal (`docs/decisions/2026-11-20-transmission-journal.md`, modifiée par `docs/decisions/2026-11-21-succession-et-captivite.md` : successeur limité à l'équipage).

### 1.2 Comment accède-t-on aux échelles supérieures ?

- **Options** : par la position acquise dans le monde (capitaine, élu, chef de gang, dirigeant de faction) ; par un mode stratégique accessible depuis un menu.
- **Recommandation** : par la position acquise. Un dirigeant de faction est un joueur qui a gravi les échelons et qui reste exposé à ceux qui le soutiennent (Bueno de Mesquita et al., théorie du *selectorate*, à vérifier).
- **Statut** : proposé : position acquise ; point de départ unique de la tranche verticale : capitaine d'un petit vaisseau, avec 2 à 4 équipiers PNJ et son robot (`docs/decisions/2026-11-25-point-de-depart-capitaine.md`, proposée ; remplace `docs/decisions/2026-11-20-acces-aux-echelles.md`).

### 1.3 Mort et persistance

- **Options** : mort définitive ; succession par un héritier (modèle *Crusader Kings*) ; réapparition.
- **Recommandation** : à trancher selon l'enjeu voulu pour chaque risque. La succession conserve les conséquences (réputation, dettes, ennemis) sans effacer le joueur.
- **Statut** : décidé : mort rare et jamais instantanée, succession (`docs/decisions/2026-11-20-mort-et-persistance.md`, modifiée par `docs/decisions/2026-11-21-succession-et-captivite.md` : succession par l'équipage, fin de partie sans équipage).

### 1.4 Objectifs

- **Constat** : un monde persistant n'a pas de victoire globale.
- **Options** : ambitions fixées par le joueur ; ambitions proposées par le jeu selon la situation du personnage ; les deux.
- **Statut** : décidé et élargi (`docs/decisions/2026-12-18-liberte-d-action-et-quetes.md`, quêtes en deux temps).

### 1.5 Rythme d'une séance de jeu

- **Tension** : délais d'information réalistes, enquêtes de plusieurs semaines, voyages de plusieurs jours.
- **Principe proposé** : le réalisme contraint les règles, pas le rythme. Pendant les attentes, le joueur agit en parallèle (ordres différés, autres affaires, délégation).
- **Statut** : décidé, k = 24 selon `docs/decisions/2026-11-20-valeur-de-k.md` (`docs/decisions/2026-11-20-rythme-et-temps.md`).

### 1.6 Gouvernance entre joueurs

- **Question** : quand plusieurs joueurs appartiennent à la même faction, qui commande, et comment perd-on ce commandement ?
- **Piste** : les mêmes règles politiques que pour les PNJ (soutiens, légitimité, contestation).
- **Statut** : décidé (`docs/decisions/2026-11-20-gouvernance-statuts.md`).

### 1.7 Le personnage quand le joueur est déconnecté

- **Question** : dans un monde persistant, le personnage reste-t-il présent et vulnérable hors connexion ?
- **Piste** : le personnage continue d'exister ; il est en sécurité s'il est à quai ou dans un lieu protégé ; les ordres donnés à l'équipage continuent de s'exécuter.
- **Statut** : décidé (`docs/decisions/2026-11-20-deconnexion.md`, modifiée par `docs/decisions/2026-11-21-complement-robot-assistant.md`).

---

## 2. La délégation et les ordres

Un capitaine passe l'essentiel de son temps à donner des ordres plutôt qu'à agir lui-même. Un PNJ qui reçoit un ordre l'exécute seul, loin du joueur, avec **ses** croyances, **ses** compétences et **ses** intérêts. Exigence d'architecture correspondante : A11 (voir `docs/decisions/2026-11-20-delegation-ordres.md`).

### 2.1 Le fond du problème : le rapport entre mandant et agent

Théorie de l'agence (Jensen et Meckling, 1976, à vérifier). Le mandant ne voit pas ce que fait l'agent, et l'agent sait des choses que le mandant ignore. Trois risques :

- **incompétence** : l'agent n'est pas à la hauteur de la mission ;
- **aléa moral** : il garde les crédits, revend l'information ;
- **compte rendu déformé** : il rend compte de façon incomplète ou mensongère.

### 2.2 Deux façons de donner un ordre

| Type | Contenu | Avantage | Limite |
| --- | --- | --- | --- |
| Ordre détaillé | séquence d'étapes et de conditions (« fais ceci, puis cela ; quand tu as X crédits, achète telle pièce chez tel fournisseur ») | contrôle | fragile : exécuté tel quel même quand la situation a changé |
| Ordre de mission | intention, contraintes, moyens (« il me faut une meilleure propulsion avant le prochain coup, budget maximum X, pas de vol ») | robuste : le PNJ s'adapte | exige un subordonné compétent et loyal |

Référence (à vérifier) : *Auftragstaktik* prussienne ; *mission command*, doctrine américaine ADP 6-0.

### 2.3 Structure d'un ordre

Un ordre est un **plan structuré**, jamais un script :

- intention (le but, en une phrase) ;
- étapes, éventuellement conditionnelles (« quand crédits ≥ X ») ;
- contraintes (budget, interdits, échéance) ;
- moyens confiés (crédits, équipement, véhicule) ;
- comptes rendus : fréquence, canal, ce qui doit être signalé immédiatement.

Le PNJ l'exécute avec un planificateur. Familles utilisées dans les jeux (à vérifier) : planification hiérarchique de tâches (HTN) ; planification par objectifs (GOAP, *F.E.A.R.*, Orkin, GDC 2006).

### 2.4 Le compte rendu de compréhension

Avant le départ, le PNJ reformule ce qu'il a compris (*confirmation brief*, doctrine américaine, à vérifier). Le joueur voit les malentendus et peut corriger. Un ordre en texte libre passe par l'arbitre, qui le traduit en plan structuré ; la traduction est montrée au joueur sous cette forme.

### 2.5 Quand ça tourne mal

Rien n'est scripté : chaque situation sort de la simulation.

| Situation | Ce que simule le moteur | Ce que le joueur apprend, et quand | Options du joueur |
| --- | --- | --- | --- |
| Échec de la mission | compétence du PNJ face à la difficulté ; aléa reproductible | ce que dit le compte rendu, s'il arrive | réessayer, envoyer quelqu'un d'autre, changer de plan |
| Mauvaise pièce rapportée | erreur de connaissance, ordre ambigu ou fraude du vendeur, chacune ayant sa cause dans le monde | au montage, ou lors d'une panne ultérieure | retourner chez le vendeur, faire expertiser, enquêter |
| Capture | les ravisseurs décident selon leurs intérêts : rançon, interrogatoire, exécution, retournement | par une demande de rançon, une rumeur, ou le silence | payer, monter un sauvetage, négocier, nier le connaître |
| Interrogatoire | loyauté et connaissances du PNJ ; le graphe d'enquête adverse reçoit de nouvelles assertions | souvent jamais, sauf par les conséquences | changer de planque, prévenir l'équipage |
| Fuite avec les crédits | aléa moral : intérêt, ancienneté, part, autres options du PNJ | quand il ne revient pas | le rechercher, payer un chasseur de primes, renoncer |
| Improvisation | un ordre de mission laisse de l'initiative | dans le compte rendu | approuver ou sanctionner |

Deux principes :

- **Le silence est une information.** Un compte rendu absent à l'heure convenue doit être interprété par le joueur.
- **Le traitement des hommes est un signal.** Abandonner un membre d'équipage capturé est vu par les autres ; leur loyauté évolue en conséquence. Les articles des pirates prévoyaient des indemnités pour les blessés (Leeson, *The Invisible Hook*, 2009, à vérifier).

---

## 3. L'interaction avec le monde

Principe directeur : **toute information présentée au joueur est une croyance de son personnage**, jamais la vérité du moteur.

### 3.1 Point de vue

- **Options** : vue de côté ou de dessus stylisée (modèles *Barotrauma*, *RimWorld*) ; troisième personne ; première personne.
- **Recommandation** : vue de côté ou de dessus stylisée pour le vaisseau et les stations. Moins coûteuse à produire, lisible pour gérer un équipage, compatible avec un graphisme sobre mais immersif.
- **Statut** : décidé : l'intérieur d'un vaisseau se voit de dessus selon le prototype Godot `tools/deck` ; les pièces rondes sont autorisées, avec une salle commune de l'équipage pour les repas et le repos envisagée en premier, et des axes de circulation adaptés (`docs/decisions/2026-12-02-prototype-visuel-godot.md`) ; la coupe reste la vue des stations ; la direction artistique générale reste à préciser.

### 3.2 Interfaces diégétiques

L'information passe autant que possible par des objets du monde : terminaux du vaisseau, communications, cartes de navigation, rapports écrits. La limitation de l'information devient naturelle : un terminal ne montre que ce que ses capteurs ou ses sources lui ont transmis. Référence (à vérifier) : Fagerholt et Lorentzon, *Beyond the HUD* (2009).

### 3.3 Le journal de bord

Décidé : voir `docs/decisions/2026-11-20-journal-de-bord.md`. Document du monde rempli par le joueur ou, à défaut, par son robot selon un protocole de consignation qui dépend du modèle de robot et de ses mises à jour. Transmis au successeur. Complété le 2026-11-21 : original dans le vaisseau, copie dans le robot, annotations séparées, ni modifiable par le joueur ni par le robot (`docs/decisions/2026-11-21-journal-original-copie-acces.md`).

### 3.4 Les vues des échelles supérieures

Les interfaces s'ouvrent avec le rôle : console de bord pour un capitaine, rapports et conseillers pour un dirigeant. **La carte stratégique est une carte de croyances**, construite à partir des rapports des subordonnés, qui peuvent être en retard, incomplets ou faux.

### 3.5 Donner des ordres

- éditeur d'ordres structuré (intention, étapes, conditions, contraintes, moyens, comptes rendus) ;
- ordres types réutilisables ;
- texte libre traduit par l'arbitre, avec compte rendu de compréhension (2.4).

### 3.6 Parler aux PNJ

- **Base** : intentions structurées correspondant aux primitives (demander, proposer, menacer, payer, mentir, transmettre une information).
- **Option** : texte libre traduit par l'arbitre en intentions structurées. Coût, latence et risque d'injection d'instructions à évaluer.
- **Statut** : à décider.

### 3.7 Le temps du point de vue du joueur

- Pas de pause dans un monde persistant multijoueur.
- Les attentes sont remplies par l'action en parallèle et la délégation (1.5, section 2).
- **Piste** : un compagnon asynchrone (web ou mobile) pour recevoir les comptes rendus et ajuster les ordres hors séance. À évaluer après la tranche verticale.

### 3.8 L'interaction dans une bulle tactique

La bulle possède son propre temps : elle peut donc fonctionner autrement que le temps réel.

- **Options** : temps réel ; tours simultanés (*WEGO*) : tous les joueurs donnent leurs ordres, puis la séquence se joue ; temps réel ralenti.
- **Référence** (à vérifier) : la série *Combat Mission* utilise des tours simultanés de 60 secondes.
- **Statut** : à décider. Le choix ne touche que l'intérieur de la bulle, pas le protocole de synchronisation.

---

## Ordre de traitement proposé

1. Rôle du joueur (1.1), dont dépendent les autres questions de la section 1.
2. Accès aux échelles (1.2) et point de vue (3.1).
3. Le cadre (époque, lieu), une fois le rôle posé.
4. Les autres questions, au fil des spécifications.

---

## 4. L'assistant personnel

Décidé : voir `docs/decisions/2026-11-20-assistant-personnel.md`. Robot fidèle, personnage du monde (pas l'interface) : accompagnateur, guide, interprète, informateur, tâches simples en autonomie. Respecte la loi locale sans gêner le joueur (lecture A). Modifiable, y compris illégalement. Sa mémoire est liée au journal de bord. Complété le 2026-11-21 : `docs/decisions/2026-11-21-complement-robot-assistant.md`, `docs/decisions/2026-11-21-protocole-commun-robots.md`, `docs/decisions/2026-11-21-acces-interfaces-topologie.md`.
