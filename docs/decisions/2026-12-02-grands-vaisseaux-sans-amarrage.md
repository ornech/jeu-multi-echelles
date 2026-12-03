# Décision proposée : grands vaisseaux sans amarrage

- **Date** : 2026-12-02
- **Statut** : remplacée par `2026-12-03-attente-et-docks.md`
- **Remplace, à l'acceptation** : `2026-11-28-arrivee-et-amarrage.md`
- **Concerne** : `2026-11-28-arrivee-et-amarrage.md`, `2026-11-28-approche-et-controle-de-station.md`, `specs/noyau/etats-marines-et-attitudes-de-depart.md`, `specs/noyau/calibrage-des-autres-classes.md`
- **Origine** : demande de JF du 2026-12-02 et commande `/changer-decision`

## 1. Raison du changement

L'ancienne décision prévoit provisoirement l'amarrage immédiat de tout vaisseau à l'arrivée, sans distinguer sa taille. JF indique que les plus gros vaisseaux ne peuvent pas s'amarrer en raison de leur taille.

## 2. Décision proposée

Les plus gros vaisseaux restent en orbite ou se déplacent : leur taille ne leur permet ni de s'amarrer ni d'utiliser un dock.

Les autres dispositions de `2026-11-28-arrivee-et-amarrage.md` sont conservées, y compris l'amarrage automatique provisoire à l'arrivée pour les vaisseaux non concernés par cette restriction.

## 3. Conséquences et points à préciser

- Les classes ou les dimensions concernées restent à définir. Les fiches de classe existantes fournissent des dimensions provisoires, mais ne fixent pas ce critère.
- L'affectation initiale aux docks devra respecter ce choix ; les 117 occupations prévues restent à vérifier une fois les vaisseaux et leurs classes attribués.
- Le sourçage de cette restriction reste à décider par JF.
- Tant que cette proposition n'est pas acceptée, la décision antérieure reste applicable ; son statut n'est pas modifié.
- Une spécification et des scénarios validés devront préciser les états, les mouvements et les opérations des vaisseaux concernés, avant tout changement du noyau. Aucun comportement nouveau n'est encore spécifié ou implémenté.
