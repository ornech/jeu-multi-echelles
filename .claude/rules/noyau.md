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
- Toute nouvelle fonction de simulation est accompagnée de tests, dont un test de reproductibilité (même graine, même résultat).
