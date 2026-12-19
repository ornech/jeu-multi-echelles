# Composant du noyau : Capacités des objets

- Statut : validée par JF le 2026-12-18 (principe validé par JF le 2026-12-18 : table des objets et de leurs capacités, premier jet limité à la carte d'accès et au pistolet, dégâts du tir portés par l'objet)
- Date : 2026-12-18
- Code : `crates/kernel/src/personal_items.rs`, `crates/kernel/src/crew_health.rs`, `crates/world/src/facts.rs`, `crates/world/src/starting.rs`
- Suppose : inventaire personnel (`cabine-privee-du-commandant.md`), santé des équipiers (`sante-des-equipiers-et-uniformes.md`), touche de projectile (`touche-de-projectile-signalee.md`).
- Source des règles : aucune source externe. Valeurs de catalogue, statut CHOIX FICTIF (`docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md`).

## 1. Objet

Ce qu'un objet permet de faire est une donnée, pas du code. Chaque type d'objet déclare ses capacités : une primitive que le noyau sait déjà appliquer, avec ses paramètres. Ajouter un objet, en cours de partie comme au départ, consiste à ajouter des lignes de catalogue.

Exemples :

- une carte d'accès du service de sécurité ouvre les portes réservées à la sécurité, et elles seules ;
- un pistolet tire ; chaque touche retire deux points de vie.

## 2. Données

- `objet` : catalogue unique des objets. Champs : désignation (clé de traduction), sprite, portable (se porte à la main, sinon passe par un conteneur), fonctions, statut, source. `fonctions` est une liste ; chaque entrée nomme une fonction et porte ses paramètres. Le nom dit où la fonction s'exécute ; un nom inconnu est refusé au chargement.
  - `ouvrir` (noyau) : paramètre `service`, service dont la carte ouvre les portes ;
  - `tirer` (noyau) : paramètre `degat`, points de vie retirés par touche ;
  - `porter` (noyau) : l'objet s'équipe.
- Les récompenses d'une quête sont une liste écrite dans son gabarit (`recompenses`). Un colis, une récompense ou une dotation de départ doit être portable.
- `dotation_de_depart` (nouvelle) : type d'objet et quantité remis à chaque personnage joueur au départ, porté. Elle remplace la liste écrite dans le code de `starting.rs`.

Premier jet : deux objets, la carte d'accès (`ouvrir`, `service` : `securite`) et le pistolet (`tirer`, `degat` : 2). Dotation initiale : pistolet et uniforme, portés ; la carte n'est remise à personne.

## 3. Règles

1. Le catalogue est transmis au noyau sous forme de faits de définition : `personal_item.capability.defined` (type d'objet, primitive, paramètres). Un fait de définition reçu en cours de partie ajoute la capacité sans redémarrage.
2. Un personnage a une capacité s'il porte un objet d'un type qui la déclare. Un objet rangé au placard ne donne aucune capacité.
3. **Tir.** Une touche `character.projectile.hit` n'est acceptée que si le tireur porte un objet de primitive `tirer`. Le noyau inscrit dans le fait le dégât de cet objet ; s'il en porte plusieurs, c'est le plus fort. La santé retire ce dégât, sans descendre sous zéro. Ceci remplace « chaque touche retire un point de vie » (`sante-des-equipiers-et-uniformes.md`, règle 1).
4. **Portes.** Une porte peut être réservée à un service (donnée du plan). La vue `aboard` transmet la liste des services que le personnage peut ouvrir, calculée par le noyau à partir de ses objets portés. Le client refuse le passage d'une porte réservée à un service absent de cette liste ; c'est une collision locale (`docs/decisions/2026-12-17-roles-client-et-moteur.md`).
5. Les identifiants des objets créés au départ suivent leur propre séquence, indépendante des entités.

## 4. Exemples attendus

- **CO-T01** : un joueur qui porte un pistolet touche un équipier à trois points de vie ; il lui en reste un. Une seconde touche le tue.
- **CO-T02** : un joueur sans arme portée signale une touche ; elle est refusée sans fait.
- **CO-T03** : un pistolet rangé au placard ne permet pas de tirer.
- **CO-T04** : un joueur qui porte la carte de sécurité reçoit `securite` dans ses services ouvrables ; sans carte, la liste est vide et le client bloque la porte réservée.
- **CO-T05** : un fait de définition de capacité reçu en cours de partie donne la capacité au porteur d'un objet de ce type.
- **CO-T06** : la dotation de départ vient du catalogue ; changer la ligne change les objets remis, sans toucher au code.

## 5. Hors périmètre

- les autres primitives (soigner, réparer, crocheter…) ;
- la munition, la portée, la précision ;
- l'achat ou le don d'objets en cours de partie (seul l'ajout d'un type au catalogue est couvert).
