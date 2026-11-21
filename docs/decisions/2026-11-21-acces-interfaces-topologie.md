# Décision : accès à l'information par interfaces reliées (topologie)

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Concerne** : `docs/decisions/2026-11-20-reseaux-portee-limitee.md` (acceptée, complétée sans modification) ; `docs/decisions/2026-11-21-complement-robot-assistant.md` ; `docs/decisions/2026-11-21-journal-original-copie-acces.md` ; architecture A8, A9, A15
- **Origine** : décisions de JF du 2026-11-21 (section 4 du texte de la session)

## Contexte

`2026-11-20-reseaux-portee-limitee.md` fixe des réseaux de données à portée limitée avec délais du monde. Le texte du 2026-11-21 ajoute une règle d'accès par chemin d'interfaces, qui vaut pour tous les agents.

## Décision

1. La **prise d'interface** du robot fonctionne **comme une carte réseau** : seule, elle ne sert à rien. Elle doit être reliée à une autre interface (vaisseau, porte, borne), et le robot n'atteint que le réseau que celle-ci lui ouvre.
2. Le robot **se synchronise sur le vaisseau** et accède aux canaux de communication **par le vaisseau**. Il communique à distance avec le joueur par les réseaux.
3. Sans aucune liaison, il ne conserve que : ses **bases embarquées**, sa **copie du journal**, la parole et ses sens.
4. **Pas d'échange d'informations entre robots** (`2026-11-21-protocole-commun-robots.md`).
5. **Principe général** : un agent n'accède à une information distante que s'il existe, à l'instant considéré, un **chemin d'interfaces reliées** jusqu'à elle, avec les **délais de communication** du monde. **La règle vaut pour tous les agents, humains compris.** Le capitaine accède à son journal par son tableau de bord ou un terminal.

## Conséquences

- L'accès est un fait du monde, calculé par le moteur à partir de la topologie des interfaces reliées à l'instant considéré ; le canal ne transporte aucun coefficient.
- Un accès à une information distante produit une connaissance datée (A8) avec provenance (A9) : date du fait, date d'acquisition au moins égale à l'événement augmenté du délai du canal.
- Invariant proposé : aucun accès distant sans chemin d'interfaces valide (voir `2026-11-21-modele-des-connaissances.md`, proposée).
- Terme ajouté au glossaire : prise d'interface.
- Le principe est « décidé dans son principe » : sa généralisation au noyau (entités, interfaces, chemins) n'est pas spécifiée.

## Points ouverts

- **Réception radio sans vaisseau (zone d'ombre 3)** : la radio est un sens de base mais n'est pas retenue parmi ce que le robot conserve sans liaison. Dépend-elle de l'antenne du vaisseau ?
- **Modèle de données** : représentation du graphe d'interfaces (nœuds, liaisons, états) et sa mise à jour dans la simulation, à spécifier dans `specs/noyau/` après validation par JF.
- **Application aux humains hors du vaisseau** : un capitaine en déplacement, captif ou hors ligne n'a pas de chemin ; cas à lister dans les cas d'usage.
- **Source** : principe inspiré de l'accès par capacités et du contrôle des flux d'information (références à vérifier : [@dennis1966programming], [@denning1976lattice]) ; non retenues comme sources établies.
