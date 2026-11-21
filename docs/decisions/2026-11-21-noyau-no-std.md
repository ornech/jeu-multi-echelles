# Décision : noyau no_std et dépassement arithmétique

- **Date** : 2026-11-21
- **Statut** : proposée
- **Concerne** : `docs/decisions/2026-11-21-langage-du-noyau.md` (acceptée ; ajoute un garde-fou, sans modifier les garde-fous 1 à 8) ; `specs/noyau/structure-du-depot.md` (SD-I1, Q10)
- **Origine** : décisions de JF du 2026-11-21 (D1, D2)

## Contexte

Le noyau doit être déterministe et tourner sans interface (`CLAUDE.md`). Dans la bibliothèque standard de Rust, l'horloge système, le système de fichiers et `HashMap` / `HashSet` (ordre d'itération non déterministe) sont hors de portée d'un crate `no_std`. Vérifié par JF dans la documentation officielle : `alloc::collections` ne contient ni `HashMap` ni `HashSet` ; `core` ne contient ni `fs`, ni `SystemTime`, ni `Instant`. Un noyau `no_std` rend donc ces interdictions vérifiables par le compilateur, au lieu de lints.

## Décision proposée

**D1. Le noyau est `no_std` (`core` + `alloc`).** Le banc G1, les tests et le serveur gardent `std`. Les données et l'horloge entrent par les traits de `ports/`, fournis par l'appelant.

**D2. Dépassement arithmétique.**
- Aux frontières du noyau (valeur venue d'un joueur ou d'une règle) : l'opération est **refusée** et l'état est inchangé.
- Dans un calcul interne : **arrêt du traitement (panique)**, car un dépassement y est un bug.

## Garde-fou ajouté à `2026-11-21-langage-du-noyau.md`

9. Noyau `no_std` : aucune dépendance du noyau à `std` ; à vérifier. Les garde-fous 1 à 8 sont inchangés.

## Conséquences

- Les dépendances du noyau doivent être compatibles `no_std` (y compris les dépendances transitives), déclarées avec `default-features = false`, et activer au besoin uniquement des fonctionnalités `alloc`.
- Les structures ordonnées (`BTreeMap`, `BTreeSet`) de `alloc` remplacent toute structure à hachage.
- Le refus aux frontières suppose des opérations vérifiées (erreur renvoyée) à ces endroits ; le lieu de consignation du refus reste ouvert (`specs/noyau/structure-du-depot.md`).
- Ferme Q10 de `specs/noyau/structure-du-depot.md`.

## À vérifier

- Cible de compilation sans `std` pour le test d'absence de `std` (nom de cible : à vérifier ; installation par `rustup`, [@rustup2026overrides] pour le champ `targets`).
- Compatibilité `no_std` des dépendances candidates (SHA-256, sérialisation, tests par propriétés) : à vérifier une à une.
