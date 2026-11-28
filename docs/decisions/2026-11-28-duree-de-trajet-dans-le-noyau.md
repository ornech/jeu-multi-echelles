# Décision : la durée d'un trajet est un calcul du noyau

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Origine** : choix de JF du 2026-11-28 (question fermée) ; rédaction de Claude
- **Précise** : `2026-11-22-constitution-et-frontiere-des-regles.md` (R3)
- **Concerne** : `specs/noyau/positions-orbitales.md`

## Décision

Le calcul de la durée d'un trajet à partir de positions en mouvement relève de la géométrie et de la mécanique du cadre : il est écrit dans le noyau, pas dans `regles/`. Les valeurs qu'il lit (orbites, accélération) restent des données.

## Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| faisable sans étendre la forme de calcul des règles, qui n'a ni racine ni répétition | changer la formule demande du code |
| module livrable avant le transport | la frontière peut s'éroder si d'autres calculs suivent : tout nouveau cas demande une décision |
