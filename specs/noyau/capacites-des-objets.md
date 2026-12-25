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

Depuis le 2026-12-22 (accord de JF), le catalogue s'étend sans nouvelle primitive : fusil (`tirer`), gourde, tablette, radio, sac à dos, casque, gants, bottes (sans effet à ce jour). Trois tables l'accompagnent :

- `convention_d_objets` : nombre maximal d'objets portés (6) et rangés au placard (8). Provisoire : sera remplacé par l'encombrement, la masse et la contenance du sac ;
- `offre_d_objet` : une boutique (fonction de salle ou kiosque), le type d'objet vendu, son prix en crédits entiers ;
- `offre_de_vaisseau` : une boutique, le préréglage vendu, le nom et le pavillon donnés au vaisseau, son prix en crédits entiers ;
- `offre_d_equipement` : une boutique, le système embarqué posé, son prix en crédits entiers, le délai de pose, la vente à l'unité ou par vaisseau complet ;
- `objet_trouvable` : un type d'objet, la fonction de salle où il traîne, un intervalle (un port sur N en reçoit un). Provisoire : au départ du monde seulement.

## 3. Règles

1. Le catalogue est transmis au noyau sous forme de faits de définition : `personal_item.capability.defined` (type d'objet, primitive, paramètres). Un fait de définition reçu en cours de partie ajoute la capacité sans redémarrage.
2. Un personnage a une capacité s'il porte un objet d'un type qui la déclare. Un objet rangé au placard ne donne aucune capacité.
3. **Tir.** Une touche `character.projectile.hit` n'est acceptée que si le tireur porte un objet de primitive `tirer`. Le noyau inscrit dans le fait le dégât de cet objet ; s'il en porte plusieurs, c'est le plus fort. La santé retire ce dégât, sans descendre sous zéro. Ceci remplace « chaque touche retire un point de vie » (`sante-des-equipiers-et-uniformes.md`, règle 1).
4. **Portes.** Une porte peut être réservée à un service (donnée du plan). La vue `aboard` transmet la liste des services que le personnage peut ouvrir, calculée par le noyau à partir de ses objets portés. Le client refuse le passage d'une porte réservée à un service absent de cette liste ; c'est une collision locale (`docs/decisions/2026-12-17-roles-client-et-moteur.md`).
5. Les identifiants des objets créés au départ suivent leur propre séquence, indépendante des entités.
6. **Limites.** Un personnage ne porte ni ne range plus d'objets que la limite reçue par fait de définition ; sans ce fait, il n'y a pas de limite. Ramassage, achat, reprise au placard, colis et récompense sont refusés si les mains sont pleines (`personal_item.hands_full`), un don si le receveur a les mains pleines (`personal_item.receiver_full`), un dépôt si le placard est plein (`personal_storage.full`).
7. **Achat.** Le personnage, présent dans la salle ou devant le kiosque qui fait l'offre, l'achète au prix du catalogue. Un seul fait (`station.shop.item.purchased`) débite l'acheteur, crédite le compte de la station et crée l'objet dans ses mains. Une commande renvoyée par le client n'est payée qu'une fois. Refus sans fait : absent, offre inconnue, crédits insuffisants, mains pleines. Le stock de la boutique n'est pas compté (`@simplification`, à remplacer par les stocks du port).
8. **Objets trouvés.** Au départ, les salles visées par `objet_trouvable` reçoivent leurs objets, posés au sol ; ils se ramassent comme tout objet posé.

## 4. Exemples attendus

- **CO-T01** : un joueur qui porte un pistolet touche un équipier à trois points de vie ; il lui en reste un. Une seconde touche le tue.
- **CO-T02** : un joueur sans arme portée signale une touche ; elle est refusée sans fait.
- **CO-T03** : un pistolet rangé au placard ne permet pas de tirer.
- **CO-T04** : un joueur qui porte la carte de sécurité reçoit `securite` dans ses services ouvrables ; sans carte, la liste est vide et le client bloque la porte réservée.
- **CO-T05** : un fait de définition de capacité reçu en cours de partie donne la capacité au porteur d'un objet de ce type.
- **CO-T06** : la dotation de départ vient du catalogue ; changer la ligne change les objets remis, sans toucher au code.
- **CO-T07** : un achat accepté débite le prix, crédite le port et met l'objet dans les mains ; renvoyé ou rejoué, il ne compte qu'une fois.
- **CO-T08** : un achat refusé (crédits, absence, mains pleines, offre inconnue) ne change rien.
- **CO-T09** : les mains prennent des objets jusqu'à la limite ; le suivant est refusé.
- **CO-T10** : au départ, les limites et les offres sont celles du catalogue.
- **CO-T11** : au départ, les objets trouvables sont dans les salles et les ports que le catalogue désigne.

## 5. Hors périmètre

- les autres primitives (soigner, réparer, crocheter…) ;
- la munition, la portée, la précision ;
- la revente d'un objet, le stock des boutiques ;
- les cartes d'accès d'autres services : aucune porte ne leur est encore réservée.
