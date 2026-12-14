# Décision : docks des habitats et des mines

- **Date** : 2026-12-14
- **Statut** : proposée
- **Origine** : consigne de JF du 2026-12-14 (« On va rajouter les docks aux habitats sans quai et un seul aux mines. On oublie les quartiers hors du port. ») ; nombres des habitats choisis par Claude
- **Modifie** : `2026-12-03-lieux-et-classes-du-depart.md`, point 4 (habitats « sans dock pour l'instant »)

## Décision

1. Les habitats de Cérès, Vesta, Pallas et Hygie reçoivent chacun 6 docks, comme une base secondaire de population comparable. Le total des établissements passe de 340 à 364 docks.
2. Chaque équipe minière (`peuplement.toml`, 600 équipes) tient une mine à un seul dock.
3. Les plans ne couvrent que le quartier du port : aucun quartier hors du port.

## Conséquences

- L'outil des plans dessine 50 établissements et 600 mines. Les mines ont leur propre recette (`data/lieux/port.json`, `recettes_propres`), provisoire.
- Les mines ne sont pas des établissements du monde : leurs docks sont lus par l'outil des plans, pas importés dans l'état zéro. Leur position n'est pas fixée.
- Le scénario « établissements, docks et populations » de `genese_du_monde.feature` compte encore 340 docks : il se modifie avec l'accord de JF.
