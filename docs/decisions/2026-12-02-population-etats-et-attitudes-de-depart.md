# Décision : population de départ, États, marines et attitudes initiales

- **Date** : 2026-12-02
- **Statut** : proposée
- **Origine** : choix de JF du 2026-12-02 (« allons-y pour 300000 habitants et 2350 organisations » ; répartition, 8 États, 4 marines, attitudes de départ « pour test » ; « Je valide » à la spécification, au format TOML et aux règles d'engagement)
- **Concerne** : `specs/noyau/etats-marines-et-attitudes-de-depart.md`, `specs/noyau/outil-edition-du-monde.md`

## 1. Décision

**P1.** Le monde de départ compte environ 300 000 habitants hors Terre (CHOIX FICTIF) : Lune 105 000, Mars 90 000, orbite terrestre 40 000, ceinture 40 000, en vaisseau 25 000.

**P2.** Il compte 2 351 organisations (CHOIX FICTIF), dont 167 000 membres affiliés ; le reste est civil non affilié, en cohortes.

**P3.** Il compte 8 États et 4 marines, avec les attitudes de départ et les règles d'engagement par défaut de la spécification citée. Aucun conflit ouvert au départ.

**P4.** Les valeurs de départ sont décrites par des fichiers TOML versionnés ; le chargeur les traduit en faits de création. Le noyau ne lit jamais de fichier.

**P5.** Toute correction (droit de douane, attitude, rattachement, règle d'engagement) passe par un fait de modification daté, émis par l'outil graphique, jamais par une écriture directe en base.

## 2. Limites

- Toutes les valeurs sont des choix fictifs de conception, jamais des règles de jeu.
- L'échelle d'attitude dépend de `2026-11-25-statuts-propriete-consequences.md` (proposée).
- P4 s'écarte du JSON des tables actuelles de `data/monde-reference/` : l'articulation est à régler dans la spécification du chargeur.
