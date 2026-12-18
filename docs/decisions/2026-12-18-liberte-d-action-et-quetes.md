# Décision : liberté d'action, objectifs et quêtes

- **Date** : 2026-12-18
- **Statut** : acceptée (JF, 2026-12-18)
- **Remplace** : `2026-11-20-liberte-d-action.md` (avec ses modifications par `2026-11-20-journal-de-bord.md` et `2026-12-18-petites-quetes-en-gabarits.md`)
- **Concerne** : `docs/experience-joueur.md` (§1.4, §3.6) ; `2026-12-18-petites-quetes-en-gabarits.md` ; `2026-12-08-contrats-autonomes-et-transports.md` ; `specs/noyau/quete-du-colis-personnel.md`
- **Origine** : commande `/changer-decision` de JF, le 2026-12-18 ; rédaction de Claude

## Raison du changement

La vision de JF sur les objectifs du joueur a changé. La décision de 2026-11-20 excluait les quêtes scriptées, et les mini-quêtes n'y entraient que comme une exception. Selon JF, il faut « intégrer en premier les mini-quêtes tout en préparant le fait que des quêtes dynamiques plus riches seront intégrées, avec des branches en fonction des choix du joueur, des opportunités ou des possibilités issues du monde ». Les quêtes deviennent donc une source normale d'objectifs, construite en deux temps. Elles ne sont plus une exception.

## Décision

### 1. Liberté d'action et conséquences (inchangé)

Le joueur a une liberté d'action complète : mentir, escroquer, voler (y compris son propre équipage), ou être honnête et loyal. Toute action a des conséquences dans le système.

1. **Aucune jauge morale dans le moteur.** Le moteur ne juge pas : ce sont les autres acteurs qui jugent.
2. **Chaque action est un fait.**
3. **Les conséquences dépendent de qui sait.** La découverte est un processus, jamais automatique.
4. **Les conséquences dépendent de qui juge**, selon ses normes et ses intérêts.
5. **La réputation se décline par public et par trait** ; elle est faite des croyances des autres.
6. **Ni l'honnêteté ni la tromperie ne sont mécaniquement le bon chemin.**

### 2. Objectifs du joueur (modifié)

- Les objectifs ont deux sources : la situation (obligations, attentes des autres, occasions, menaces) et les quêtes que proposent les acteurs du monde (§3).
- Le répétitif se délègue, le décisif se joue : ordres permanents (A11).
- Les obligations produisent des dilemmes, pas des corvées.
- Le point de départ est une situation en cours, tirée de l'état du monde.
- Le joueur déclare ses ambitions ; elles sont consignées dans son journal de bord.
- Chronique : biographie lisible tirée du FactLog, transmise au successeur.

### 3. Quêtes, en deux temps

**Premier temps : mini-quêtes.** De petites quêtes en mini-scénarios simples, décrites par des gabarits en données (`2026-12-18-petites-quetes-en-gabarits.md`, dont les règles restent valables) :

- chaque gabarit est porté par un PNJ demandeur et se déclenche à partir de l'état du monde, par un tirage déterministe ;
- les étapes sont fixes et ordonnées ;
- les textes sont des clés traduites ;
- toute sortie du scénario est réglée par le monde : destinataire mort ou parti, objet volé, délai dépassé.

**Second temps : quêtes dynamiques.** Plus tard viendront des quêtes plus riches, dont les branches dépendent des choix du joueur, des opportunités ou des possibilités issues du monde. Elles auront leur propre spécification. Les règles suivantes s'appliquent déjà aux deux temps, pour que le second prolonge le premier sans le refaire :

| Règle | Contenu |
| --- | --- |
| Primitives | chaque étape ou branche est une combinaison de primitives existantes, jamais une action scriptée |
| Gabarits en données | gabarits et branches sont des données de catalogue, transmises au noyau comme faits de définition ; aucun gabarit dans le code |
| Branche ouverte par un fait | une branche ne s'ouvre que sur un fait : une intention du joueur validée, ou un fait du monde ; jamais sur un compteur caché du gabarit |
| Conséquences par le monde | le gabarit ne juge pas : l'issue d'une quête a les mêmes conséquences que l'action équivalente hors quête (§1) |
| Monde sans joueur | un PNJ peut prendre une quête ; le monde continue si personne ne la prend |
| Pas d'anticipation dans le code | le premier temps ne contient aucun code pour les branches ; seule cette décision les prépare |

### 4. Règle de conception (inchangée)

Toute spécification d'une activité du joueur nomme ses décisions intéressantes (arbitrage, incertitude, conséquences durables). Sans décision de ce type, l'activité est déléguée ou automatisée. Une quête de l'un ou l'autre temps y est soumise.

### 5. Exigence non négociable A13 : normes et valeurs en données (inchangée)

Les normes et valeurs des acteurs (cultures, organisations, individus) sont des données sourcées.

### 6. Décisions à prendre

- Tromperie entre joueurs : autorisée dans le jeu ; frontière de sécurité précisée dans `2026-11-20-authentification.md`.
- Représentation des actes graves : ce que le jeu montre et à quel niveau de détail (classification PEGI).
- Quêtes dynamiques : forme des branches, déclencheurs, enchaînement de quêtes ; à trancher au moment de leur spécification.

## Conséquences

- `2026-12-18-petites-quetes-en-gabarits.md` n'est plus une exception : elle décrit le premier temps des quêtes. Sa section 2, qui réécrivait une puce de l'ancienne décision, est absorbée par le §3 de la présente décision.
- `docs/experience-joueur.md` (§1.4) renvoie à la présente décision.
- La spécification du colis personnel et son code sont conformes au premier temps ; ils ne changent pas.
- Les quêtes dynamiques demandent une décision ou une spécification à elles avant tout code.

## Références

axelrod1984evolution ; greif1993contract ; leeson2009invisible.
