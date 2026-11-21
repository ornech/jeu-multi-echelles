# Décision : noyau no_std et dépassement arithmétique

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Concerne** : `docs/decisions/2026-11-21-langage-du-noyau.md` (acceptée ; ajoute un garde-fou, sans modifier les garde-fous 1 à 8) ; `specs/noyau/structure-du-depot.md` (SD-I1, Q10)
- **Origine** : décisions de JF du 2026-11-21 (D1, D2)

## Contexte

Le noyau doit être déterministe et tourner sans interface (`CLAUDE.md`). Dans la bibliothèque standard de Rust, l'horloge système, le système de fichiers et `HashMap` / `HashSet` (ordre d'itération non déterministe) sont hors de portée d'un crate `no_std`. Consulté par l'assistant (Claude) le 2026-11-21 dans la documentation officielle, par extraction de page (outil de lecture), non par JF [@rustdoc2026alloccollections ; @rustdoc2026core] : `alloc::collections` ne contient ni `HashMap` ni `HashSet` ; `core` ne contient ni `fs`, ni `SystemTime`, ni `Instant`. L'emplacement de ces types dans `std` vient de la connaissance générale de Rust, non de ces pages (à vérifier). Un noyau `no_std` rend donc ces interdictions vérifiables par le compilateur, au lieu de lints.

## Décision proposée

**D1. Le noyau est `no_std` (`core` + `alloc`).** Le banc G1, les tests et le serveur gardent `std`. Les données et l'horloge entrent par les traits de `ports/`, fournis par l'appelant.

**D2. Dépassement arithmétique.**
- Tout dépassement dont la cause est une action d'un joueur ou une valeur de règle, y compris en combinaison avec l'état (par exemple un montant ordinaire vers un compte presque plein) : l'opération est **refusée** et l'état est inchangé.
- Tout dépassement dont la cause est une erreur de logique interne : **arrêt du traitement (panique)**, car c'est un bug.
- Cette définition de la frontière est validée par JF le 2026-11-21 (Q16 de `specs/noyau/structure-du-depot.md`) : l'ordre est refusé, rien ne bouge ; la panique reste réservée à une erreur de logique interne.

## Garde-fou ajouté à `2026-11-21-langage-du-noyau.md`

9. Noyau `no_std` : aucune dépendance du noyau à `std` ; à vérifier. `#![no_std]` n'interdit pas à lui seul `extern crate std;` (comportement de Rust connu de l'assistant, à vérifier) : la garantie est portée par la compilation sans `std` (SD-T17). Les garde-fous 1 à 8 sont inchangés.

## Conséquences

- Les dépendances du noyau doivent être compatibles `no_std` (y compris les dépendances transitives), déclarées avec `default-features = false`, et activer au besoin uniquement des fonctionnalités `alloc`.
- Les structures ordonnées (`BTreeMap`, `BTreeSet`) de `alloc` remplacent toute structure à hachage.
- Le refus aux frontières suppose des opérations vérifiées (erreur renvoyée) à ces endroits ; le refus est consigné dans le journal de sécurité, à part, non rejoué (JI-I6), et le joueur est informé du refus dans tous les cas (validé par JF le 2026-11-21, Q13 de `specs/noyau/structure-du-depot.md`).
- Ferme Q10 de `specs/noyau/structure-du-depot.md`.

## À vérifier

- Unification des fonctionnalités de Cargo et champ `resolver` explicite dans le `Cargo.toml` racine : à vérifier, documentation non consultée.
- Cible de compilation sans `std` pour le test d'absence de `std` (nom de cible : à vérifier ; installation par `rustup`, [@rustup2026overrides] pour le champ `targets`).
- Compatibilité `no_std` des dépendances candidates (SHA-256, sérialisation, tests par propriétés) : à vérifier une à une.
