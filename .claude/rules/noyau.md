---
paths:
  - "src/**"
  - "tests/**"
---

# Code du noyau

- Aucun appel à l'horloge système ni à un générateur aléatoire global dans la simulation.
- Pas de flottant pour la monnaie, les effectifs ou les stocks.
- Les entités sont des identifiants, pas des objets qui se référencent entre eux.
- Le format des faits est versionné.
- Toute nouvelle fonction de simulation est accompagnée de tests, dont un test de reproductibilité (même racine de hasard, même résultat).
- Aucun acteur (joueur, PNJ, arbitre) n'émet de fait : il émet une intention, validée par le validateur d'intentions.
- Tout type de fait déclare ses émetteurs (`x-emitters`) et ses kinds (`x-kinds`) dans son schéma ; l'écriture vérifie ces autorisations.
- Un fait enregistré n'est jamais modifié ; une correction passe par un fait de compensation.
- Identifiants de faits déterministes ; aucune génération aléatoire.
- Le serveur n'envoie au client que les croyances du personnage du joueur, jamais la vérité du moteur (A15).
