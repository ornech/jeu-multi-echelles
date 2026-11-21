# Décision : modèle des connaissances d'un agent (vérité, croyances, capacités)

- **Date** : 2026-11-21
- **Statut** : proposée
- **Concerne** : architecture A8 (vérité et croyances), A9 (provenance), A15 (le client ne reçoit que des croyances) ; `docs/decisions/2026-11-21-acces-interfaces-topologie.md` ; `docs/decisions/2026-11-21-journal-original-copie-acces.md` ; `docs/decisions/2026-11-21-dialogues-generes.md`
- **Origine** : propositions de la session claude.ai du 2026-11-21

## Contexte

Le robot assistant ajoute des bases embarquées, des capteurs et une copie du journal. Il faut dire ce que sait un agent, depuis quand, et sur quel chemin. Cette fiche est une **proposition**.

## Proposition

### Trois couches

1. **Vérité** : l'état réel du monde, connu du seul moteur.
2. **Croyances avec provenance** : ce que l'agent tient pour vrai, avec la date du fait, la date d'acquisition et la chaîne d'acquisition (A8, A9).
3. **Capacités** : ce que l'agent peut percevoir ou consulter (capteurs, bases, interfaces reliées).

### Règles d'ajout

- Une **base ajoutée** donne accès à son contenu **à sa date**.
- Un **capteur ajouté** ne donne que des perceptions **futures**.
- L'**ignorance est explicite** : « sait », « sait qu'il ne sait pas », « ne le concerne pas ».
- Une **copie** est une connaissance datée de sa dernière synchronisation.

### Cinq invariants (tests de propriétés, `proptest`)

1. Tout fait de la vue a une **chaîne d'acquisition valide**.
2. Date d'acquisition ≥ date de l'événement + **délai du canal**.
3. **Aucune perception antérieure** à l'ajout d'un capteur.
4. La vue transmise à un modèle est un **sous-ensemble des connaissances**.
5. **Aucun accès distant sans chemin d'interfaces valide.**

## Recouvrement avec des décisions existantes

Cette proposition recoupe des décisions déjà prises ; la fusion ou la hiérarchie est à trancher par JF.

- **`provenance-etiquetage`** : la chaîne d'acquisition et la provenance y sont déjà traitées ; l'invariant 1 pourrait en être une conséquence.
- **`etiquetage-sans-marque-secrete`** : l'invariant 4 et la vue transmise au modèle doivent rester compatibles avec l'interdiction de marque secrète.
- **`interface-visualisation`** : la vue du client (A15) et la vue transmise à un modèle sont deux projections des croyances ; leur définition devrait être commune.
- **`2026-11-21-acces-interfaces-topologie.md`** : l'invariant 5 est la traduction en test de son principe général.

## Points ouverts

- **Statut** : à accepter, fusionner ou rejeter après lecture des trois décisions citées.
- **Représentation** : où vit la couche « capacités » dans `specs/noyau/` ; lien avec `specs/noyau/entites.md`.
- **Ignorance explicite** : coût en données et sens pour les croyances fausses.
- **Sources** : [@fagin1995reasoning] (connaissance), [@w3c2013provo] (provenance), [@evans2014versu] (croyances dans un jeu) : pistes, toutes à vérifier.
