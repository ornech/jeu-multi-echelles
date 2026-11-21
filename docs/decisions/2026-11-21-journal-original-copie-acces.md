# Décision : journal de bord, original, copie du robot, accès et annotations

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Concerne** : `docs/decisions/2026-11-20-journal-de-bord.md` (acceptée, modifiée par cette fiche) ; `docs/decisions/2026-11-20-transmission-journal.md` (acceptée, modifiée par `2026-11-21-succession-et-captivite.md`) ; `docs/architecture.md` (section « Journal de bord », l. 143-148, à adapter) ; `docs/decisions/2026-11-21-acces-interfaces-topologie.md`
- **Origine** : décisions de JF du 2026-11-21 (section 10 du texte de la session) ; arbitrage de JF du 2026-11-22 (ligne i : le nouveau texte prévaut)

## Contexte

`2026-11-20-journal-de-bord.md` fait du journal un document du monde « rempli par le joueur ou, à défaut, par son robot », et `docs/architecture.md` précise qu'il « peut être falsifié par le joueur », « contient la mémoire du robot » et est « rempli par le joueur ou son robot ». Le texte du 2026-11-21 sépare l'original (dans le vaisseau) de la copie (dans le robot) et interdit la modification par le joueur comme par le robot.

## Décision

1. **L'original du journal est dans le vaisseau.** Le capitaine y accède **en entier** par son tableau de bord ou un terminal (chemin d'interfaces, `2026-11-21-acces-interfaces-topologie.md`).
2. **Le robot en détient une copie**, à jour de sa **dernière synchronisation** avec le vaisseau. Le robot garde la copie des journaux qu'il a tenus. La copie est une connaissance datée de sa dernière synchronisation (A8).
3. Le journal est lié **au vaisseau et au capitaine**.
4. Le robot **assiste le capitaine dans la saisie**, pour que les autorités obtiennent rapidement ce que leur juridiction exige pour autoriser un atterrissage ou un survol (manifeste des passagers et des marchandises, etc.).
5. Contenu : navigation (décollages, trajectoires, escales) et vie de bord (quarts, avaries) **obligatoires** ; rencontres et transactions **facultatives**. Les entrées du robot restent en identifiant de message et paramètres (A12).
6. Transmission aux autorités : **selon la juridiction**. Les autorités peuvent exiger la **partie obligatoire** lors d'un contrôle.
7. Valeur : **document officiel**, qui peut aussi **déclencher un contrôle** des autorités.
8. Le joueur peut **lire et annoter** le journal tenu par le robot ; les annotations sont **séparées et identifiées**. Le journal n'est **modifiable ni par le joueur ni par le robot**, seulement annotable. Cette règle prévaut sur « peut être falsifié par le joueur » de l'architecture.
9. **Contrebande** : possible en **cachant la marchandise au robot**, ou par une **déclaration déposée par le joueur** sous sa responsabilité.

## Effet sur les décisions antérieures

- `2026-11-20-journal-de-bord.md` : passe à « acceptée, modifiée par » cette fiche et `transmission-journal`. Les points modifiés : « rempli par le joueur » (désormais annoté), journal lié au joueur (désormais lié au vaisseau et au capitaine).
- `2026-11-20-transmission-journal.md` : « Saisir le journal donne aussi accès à la mémoire du robot » est modifié (voir `2026-11-21-succession-et-captivite.md`) ; le canal exigé par cette décision est bloqué par la captivité (voir cette fiche).
- Architecture, lignes 143-148 : à adapter à l'étape 3 de la mission (falsification par le joueur, « contient la mémoire du robot », « rempli par le joueur ou son robot »). Cette fiche ne modifie pas ces lignes.

## Conséquences

- Deux supports du même journal : l'original (vaisseau) et la copie (robot, datée). Leur divergence entre deux synchronisations est un fait du monde, non une erreur.
- Une copie saisie aide les autorités ; l'original saisi aussi. Ce qui est lisible dépend du chemin d'interfaces.
- Terme ajouté au glossaire : copie du journal.
- Aucune modification de `specs/`, `regles/`, `src/`, `tests/` ici ; les dépendances sont listées à l'étape 3.

## Points ouverts

- **Droits ou connaissance du successeur (zone d'ombre 2)** : le successeur connaît-il le contenu du journal dès la succession, ou seulement après l'avoir consulté ? Voir aussi `2026-11-21-succession-et-captivite.md`.
- **Schéma de la juridiction (zone d'ombre 7)** : contenu exigé, transmission, valeur du journal, contrôles.
- **Synchronisation** : fréquence et conditions (liaison avec le vaisseau) à spécifier ; la divergence entre original et copie à rendre testable.
- **Sources** : journal de bord maritime, carnet de route et compte rendu matériel en aéronautique, convention FAL [@imo1965fal], plan de vol [@icao2026planvol] : pistes, toutes à vérifier.
