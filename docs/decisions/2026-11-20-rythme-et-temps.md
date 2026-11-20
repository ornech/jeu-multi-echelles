# Décision : rythme et rapport temps du monde / temps réel

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-20-valeur-de-k.md` (k fixé)
- **Concerne** : `docs/experience-joueur.md` (question 1.5) ; architecture (temps et synchronisation)

## Décision

1. **Un seul rapport k** entre temps du monde et temps réel, pour tout le monde. Toutes les durées sourcées sont converties avec ce même k : les proportions réelles sont préservées.
2. **Les scènes jouées en personne** (combat, négociation, infiltration) se déroulent dans des bulles qui ralentissent localement le temps du monde, à vitesse humaine. Prolongement des bulles tactiques et de la dilatation du temps.
3. **L'absence du joueur** est couverte par les ordres permanents, le robot, le journal de bord et le traitement du personnage déconnecté (question 1.7).

## Point technique à vérifier en phase 4

Les régions dont l'horloge diverge temporairement sont synchronisées de façon conservatrice. Les délais de communication réalistes fournissent le lookahead nécessaire : une région ne peut recevoir une information d'une autre plus vite que ce délai (exemple : délai de la lumière Terre-Mars, environ 3 à 22 minutes selon les positions). Analyse à confirmer par prototype.

## Point ouvert

Valeur de k : à fixer après le choix du cadre et de sa technologie de propulsion, pour que les trajets courants tiennent dans une séance de jeu.
