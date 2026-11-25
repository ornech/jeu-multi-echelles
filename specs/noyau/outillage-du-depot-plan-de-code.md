# Plan de code : outillage du dépôt (SD-T01 à T04, T06, T07, T12, T17)

- Statut : **validé par JF le 2026-11-25** (Q-P1 oui, Q-P2 oui : arrêt et question à JF si des flottants apparaissent hors `g1_bench`)
- Date : 2026-11-25
- Porte visée : phase 2 (étape 14, hors critère de G1)
- Réalise `specs/noyau/outillage-du-depot.md` (validée le 2026-11-25). Ce plan ne modifie ni cette spécification, ni une règle du jeu, ni une valeur du monde, ni une décision acceptée. SD-T08 est reporté (Q7) et n'est pas dans ce plan.
- Les tests de `specs/noyau/structure-du-depot.md` (SD-T05, T09 à T11, T13 à T16, T18) ne sont pas dans ce plan : cette spécification n'est pas l'objet de la validation du jour.

## 1. État du dépôt relevé le 2026-11-25

| Élément | Relevé |
| --- | --- |
| `rust-toolchain.toml`, `rustfmt.toml` | absents |
| `[workspace.lints]`, `[lints] workspace = true` | absents (aucun `Cargo.toml` de crate) |
| `overflow-checks` explicite dans les profils | absent |
| `tests/negative/` | absent |
| `resolver = "3"`, édition 2024, noyau `#![no_std]` | présents |
| Flux `.github/workflows/rust.yml` | installe `stable` flottant, sans version exacte ni `--locked` |
| `Cargo.lock` suivi par git | à vérifier par SD-T07 |
| Cible `thumbv7em-none-eabi` | non installée (seule `x86_64-unknown-linux-gnu`) |

## 2. Mécanisme

Comme les gardes existantes : un script `tools/garde_outillage.sh` (explicite, sans éditeur interactif), son test `tests/tools/test_garde_outillage.py`, branché dans `tools/verifier.sh`. Les fichiers fautifs sont dans `tests/negative/` (noms `^[a-z0-9_.]+$`, hors de tout crate, Q3 de `structure-du-depot.md`). Le script copie `crates/kernel` dans un répertoire jeté, ajoute un fichier fautif, lance la commande et exige un code de sortie non nul ; la copie sans fichier fautif doit réussir (sinon le test négatif ne prouve rien).

## 3. Lots (un commit par lot, `verifier.sh` vert à chaque fois)

| Lot | Contenu | Tests |
| --- | --- | --- |
| 1 | `rust-toolchain.toml` (1.100.0, composants `rustfmt` et `clippy`, cible `thumbv7em-none-eabi`) ; `rustfmt.toml` minimal ; flux CI aligné (version exacte, `--locked`) | SD-T07 : fichier présent et version exacte, `Cargo.lock` suivi, `cargo build --workspace --locked` réussit ; négatif : dépendance modifiée sans verrou fait échouer `--locked` |
| 2 | `[workspace.lints]` (`unsafe_code = "forbid"`, `clippy::float_arithmetic = "deny"`) et `[lints] workspace = true` dans chaque crate ; exception documentée pour `g1_bench` (Q4) | SD-T12 (propriété) : chaque `Cargo.toml` de crate du noyau hérite ; SD-T01 : fichier fautif en `f64` fait échouer clippy ; SD-T06 : bloc `unsafe`, puis `#![allow(unsafe_code)]`, font échouer la compilation |
| 3 | Profils : `overflow-checks = true` explicite dans `dev`, `release`, `test`, `bench` | SD-T04 (propriété) ; SD-T03 : addition entière qui déborde à l'exécution fait échouer `cargo test --release --locked` |
| 4 | Test de propriété du produit `u128` de deux `u64` maximaux | SD-T02 |
| 5 | Mise en forme du dépôt sous `cargo fmt` | SD-T12 (négatif) : fichier mal formaté fait échouer `cargo fmt --all --check` |
| 6 | `cargo build -p kernel --locked --target thumbv7em-none-eabi` | SD-T17 ; `rustup target add` consigné dans les commandes de la CI |

L'ordre met d'abord ce qui fixe la reproductibilité (lot 1), puis les garde-fous du code (lots 2 à 4), puis le format (lot 5), puis la cible sans `std` (lot 6), la plus susceptible d'échouer.

## 4. Pièges relevés avant le code

- **Lints sur du code existant** : activer `float_arithmetic = deny` et `forbid(unsafe_code)` peut faire échouer le noyau, le banc, le monde jouet ou le serveur (flottants de mesure du banc, Q4). Le lot 2 commence par un relevé des violations ; l'exception de `g1_bench` est écrite avec son motif ; toute autre violation est signalée à JF, non masquée par un `allow`.
- **Cible 32 bits** : le noyau utilise-t-il `usize` ou des atomiques 64 bits ? Un échec du lot 6 sans lien avec `std` serait corrigé dans le noyau seulement si un test l'exige ; sinon question à JF (change éventuellement une valeur de portabilité).
- **Formatage du dépôt** (lot 5) : `cargo fmt` peut toucher beaucoup de fichiers ; le lot est un commit à part, sans autre changement.
- **Empreintes de référence** : aucun lot ne doit les modifier ; `verifier.sh` les contrôle.
- **Version exacte et CI** : la CI installe exactement 1.100.0 ; une montée de version est une décision.
- **Aucune dépendance ajoutée** par ce plan.

## 5. Questions fermées pour JF

- **Q-P1** (oui, 2026-11-25). Valides-tu ce plan (six lots, mécanisme de la section 2) ? oui / non
- **Q-P2** (oui, 2026-11-25). Si le relevé du lot 2 révèle des violations de `float_arithmetic` hors `g1_bench`, dois-je m'arrêter pour te les soumettre ? (proposé : oui, car l'exception ou la correction touche une règle d'outillage décidée) oui / non
