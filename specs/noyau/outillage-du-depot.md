# Composant du noyau : outillage du dépôt

- Statut : à valider par JF (contenu déplacé de `specs/noyau/structure-du-depot.md` le 2026-11-23 ; validé par JF le 2026-11-21 avec réserves ; aucune exigence, aucun identifiant ni critère modifié)
- Date : 2026-11-21 (déplacement : 2026-11-23)
- Porte visée : G1

## 1. Objet

Fixer l'outillage de vérification (chaîne d'outils, format, lints, profils, commandes) et la politique des dépendances externes du noyau, et rendre vérifiables par un test les garde-fous de `docs/decisions/2026-11-21-langage-du-noyau.md` (acceptée) et celui de `docs/decisions/2026-11-21-noyau-no-std.md` (acceptée) qui relèvent de l'outillage. L'organisation du code et la règle de dépendance sont dans `specs/noyau/structure-du-depot.md`. Aucun code n'est écrit par cette spécification ; aucune valeur non décidée n'est tranchée (voir section 7).

## 2. Exigences couvertes
| Exigence | Renvoi à l'architecture | Décision(s) qui la précisent |
| --- | --- | --- |
| A1, A2, A6 (noyau déterministe, entiers, journal) : rendues vérifiables par l'outillage | `docs/architecture.md` §5, §8, §12 | `docs/decisions/2026-11-21-langage-du-noyau.md` (garde-fous 1 à 7) ; `docs/decisions/2026-11-21-noyau-no-std.md` (acceptée) |
| Langue du code, conventions Rust (rustfmt, clippy) | `CLAUDE.md` | `docs/decisions/2026-11-21-conventions-rust.md` |
| Premier banc de performance G1 tôt en phase 1 (garde-fou 8) | `docs/feuille-de-route.md` (phase 1) | `docs/decisions/2026-11-21-langage-du-noyau.md` |

### 2.1 Outillage

- `rust-toolchain.toml` : version exacte de la chaîne d'outils (valeur : Q6), composants `rustfmt` et `clippy`.
- `rustfmt.toml` : options standard, sans réglage non nécessaire.
- Lints dans `[workspace.lints]`, hérités par chaque crate (`[lints] workspace = true`) : `unsafe_code = "forbid"` ; `clippy::float_arithmetic = "deny"`. Les interdictions d'horloge, de fichier, de réseau et de `HashMap` ne reposent pas sur des lints : elles résultent de `no_std` pour l'importation directe, et de SD-T17 pour `extern crate std;` (à vérifier).
- Profils : `overflow-checks = true` explicite dans `[profile.release]`, et dans `[profile.bench]` (qui hérite de release) ; le profil `dev` l'active par défaut, sa valeur est aussi écrite explicitement.
- Commandes de vérification (à copier-coller) :
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo test --workspace --locked` puis `cargo test --workspace --release --locked` (profils dev puis release)
  - `cargo build -p kernel --locked --target <cible sans std>` (nom de la cible : à vérifier, Q15). Avec `-p kernel` seul, jamais `--workspace` : les autres crates utilisent `std` (unification des fonctionnalités, voir section 6).

### 2.2 Dépendances externes

Règle générale : toute dépendance externe est justifiée par écrit (besoin, alternative écartée) dans une décision de `docs/decisions/`, et sa version est fixée exactement dans `Cargo.toml` (`=x.y.z`) en plus de `Cargo.lock`. Aucune dépendance du noyau n'est ajoutée sans cette justification ni sans compatibilité `no_std` (`default-features = false`). Les dépendances candidates sont listées en Q5 et ne sont pas tranchées.

## 4. Invariants

- **SD-I2** Chaque crate du noyau hérite des lints de l'espace de travail ; aucun ne les redéfinit à un niveau plus faible.
- **SD-I3** Aucune arithmétique flottante dans le noyau.
- **SD-I4** La vérification des dépassements d'entiers est activée dans tous les profils de compilation, y compris optimisés.
- **SD-I6** Aucun bloc `unsafe` dans le noyau, et aucun moyen local de lever l'interdiction.
- **SD-I7** La compilation est reproductible : chaîne d'outils et versions de dépendances fixées et versionnées.

Les invariants SD-I1, SD-I5, SD-I8, SD-I9 et SD-I10 sont dans `specs/noyau/structure-du-depot.md`.

## 5. Critères d'acceptation

Les tests « négatifs » utilisent les fichiers de `tests/negative/` : copiés dans une copie jetable du crate `kernel`, ils doivent faire échouer la commande indiquée (code de sortie non nul), alors que la copie sans eux la réussit. Si le fichier fautif ne fait pas échouer la vérification, le test échoue.

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `SD-T01` | garde-fou 3 (SD-I3) | Un fichier fautif réalisant une addition et une multiplication sur des `f64` fait échouer `cargo clippy ... -D warnings` sur le noyau. | négatif |
| `SD-T02` | garde-fou 1 (SD-I3) | Le produit de deux `u64` de valeur maximale, calculé en `u128`, est exact et ne déborde pas (valeur comparée à une référence écrite en entiers). | propriété |
| `SD-T03` | garde-fou 2 (SD-I4) | Un fichier de test fautif dont l'addition entière déborde à l'exécution (valeur non évaluable à la compilation) fait échouer `cargo test --release --locked` par une panique de dépassement (D2 : un dépassement dans un calcul interne est un bug et arrête le traitement). | négatif |
| `SD-T04` | garde-fou 2 (SD-I4) | Le `Cargo.toml` racine porte `overflow-checks = true` explicitement dans les profils `dev`, `release`, `test` et `bench`. | propriété |
| `SD-T06` | garde-fou 5 (SD-I6) | Un fichier fautif contenant un bloc `unsafe` fait échouer la compilation ; un second, qui ajoute `#![allow(unsafe_code)]`, échoue aussi. | négatif |
| `SD-T07` | garde-fou 6 (SD-I7) | `rust-toolchain.toml` existe et fixe une version exacte ; `Cargo.lock` est suivi par git ; `cargo build --workspace --locked` réussit ; avec une dépendance modifiée sans mise à jour du verrou, il échoue. | propriété / négatif |
| `SD-T08` | garde-fou 7 | L'intégration continue exécute la suite de tests sur au moins deux systèmes d'exploitation (Q7) et l'empreinte du journal d'une exécution de référence (graine fixe) est identique entre eux. | métamorphique |
| `SD-T12` | conventions Rust (SD-I2) | Un fichier fautif mal formaté fait échouer `cargo fmt --all --check` ; chaque `Cargo.toml` de crate du noyau contient `[lints]` avec `workspace = true`. | négatif / propriété |
| `SD-T17` | garde-fou « noyau `no_std` » (SD-I1) | Le noyau se compile pour une cible sans bibliothèque standard (nom de la cible : à vérifier, Q15), avec `cargo build -p kernel` seul (pas `--workspace`), ce qui prouve l'absence de dépendance à `std`, y compris `extern crate std;`, directe ou transitive. | propriété |

Les tests SD-T05, SD-T09 à SD-T11, SD-T13 à SD-T16 et SD-T18 sont dans `specs/noyau/structure-du-depot.md`.

## 6. Cas limites

- Un lint de Clippy dont le groupe est « restriction » est désactivé par défaut : il ne s'applique que s'il est activé explicitement dans `[workspace.lints]` (SD-T01 le vérifie).
- Un fichier de test peut contenir `#![allow(...)]` : `forbid` ne peut pas être abaissé, mais `deny` le peut. Le niveau retenu pour chaque lint est donc à fixer (Q9).
- Le banc G1 mesure du temps réel et peut utiliser des flottants pour ses statistiques : il ne peut pas partager sans exception les lints du noyau (Q4).
- Les tests d'intégration (`crates/kernel/tests/`) sont compilés comme des crates distincts : ils doivent hériter des mêmes lints (SD-T12).
- Une dépendance transitive peut introduire `unsafe` ou des flottants : l'interdiction vaut pour le code du dépôt, non pour le code des dépendances (Q5 : critères d'admission). Une dépendance qui requiert `std` ne se compile pas dans le noyau (SD-T17).
- Unification des fonctionnalités de Cargo : en compilant tout l'espace de travail, une fonctionnalité `std` activée par un autre crate peut être activée aussi pour une dépendance du noyau ; la compilation sans `std` se fait donc avec `-p kernel` seul. À vérifier : documentation non consultée.
- Le champ `resolver` doit être explicite dans le `Cargo.toml` racine (un espace de travail virtuel n'en déduit pas de l'édition) : à vérifier, documentation non consultée (Q15).
- Une panique est possible dans un noyau `no_std` : la stratégie de panique (arrêt ou déroulement) n'est pas fixée ici.

## 7. Questions ouvertes

Chaque question porte son état : validée par JF (en bloc), fermée par décision de JF, ou ouverte (Q6, Q7, Q15, reprises en section 10). Les questions Q1, Q2, Q3, Q8, Q10, Q13 et Q16 sont dans `specs/noyau/structure-du-depot.md`.

- **Q4** (validée par JF le 2026-11-21, en bloc) Portée de `clippy.toml` et des lints du noyau, réduite à ce qui reste : `float_arithmetic` pour le noyau, avec exception documentée pour `g1_bench` (flottants de mesure). Les interdictions d'horloge, de fichier, de réseau relèvent de `no_std` (D1). À vérifier : le comportement des lints avec plusieurs fichiers de configuration (non consulté). Bloque : SD-T01.
- **Q5** (validée par JF le 2026-11-21, en bloc) Dépendances candidates, sans trancher, existence et versions à vérifier : SHA-256 (par exemple `sha2`) ; sérialisation JSON (par exemple `serde`, `serde_json`), la canonicalisation (clés triées, entiers seulement) pouvant être écrite en interne ; Philox 4×64-10 (écriture interne avec vecteurs de référence, ou crate existant) ; tests par propriétés (par exemple `proptest`) ; banc de mesure (par exemple `criterion`, réservé au banc). Critère d'admission proposé : compatible `no_std` (`default-features = false`), sans flottant ni `unsafe` dans les chemins utilisés ; maintenance à apprécier. Le banc `criterion` (std) reste réservé à `g1_bench`. Bloque : `[dependencies]`, SD-T10.
- **Q6** (ouverte, réserve) Version exacte de la chaîne d'outils, édition Rust, version minimale supportée. Proposition : dernière version stable au jour de création, fixée par une décision. Bloque : `rust-toolchain.toml`, SD-T07.
- **Q7** (ouverte, réserve) Systèmes d'exploitation de SD-T08 et service d'intégration continue. Proposition : Linux et un second système (Windows ou macOS) ; service à choisir. Bloque : SD-T08.
- **Q9** (validée par JF le 2026-11-21, en bloc) Niveau de chaque lint (`deny` ou `forbid`). Proposition : `forbid` pour `unsafe_code` ; `deny` pour `float_arithmetic`. Bloque : SD-T06.
- **Q11** (validée par JF le 2026-11-21, en bloc) Interdiction des types flottants `f32` / `f64` en tant que valeurs : `float_arithmetic` vise l'arithmétique, pas la présence du type, et `core` contient ces types. Proposition : accepter cette limite (SD-T01 ne couvre que l'arithmétique), sauf mécanisme vérifié. Bloque : couverture complète de SD-I3.
- **Q12** Fermée par D1 : sans `HashMap` ni `HashSet` dans un noyau `no_std`, un lint d'itération sur types à hachage est sans objet.
- **Q14** (fermée par décision de JF le 2026-11-21) La suite de tests s'exécute-t-elle en profil dev et en profil release ? Réponse : oui, dans les deux profils (section 2.1).
- **Q15** (ouverte, réserve) Nom de la cible de compilation sans `std` pour SD-T17 : à vérifier (documentation de `rustup` et de la plateforme de cibles de Rust, non consultée). Ajouter : valeur du champ `resolver` du `Cargo.toml` racine (proposition : explicite, version moderne ; à vérifier, documentation non consultée). Bloque : SD-T17.

## 8. Sources

Sources techniques : elles justifient une technique, jamais une règle de jeu. Toutes au statut a-verifier ; consultation le 2026-11-21 par lecture de la page ; pour la ligne (f), par l'assistant, par extraction de page, non par JF.

| Point | Clé | Statut de lecture | Adresse |
| --- | --- | --- | --- |
| (a) lint sur l'arithmétique flottante : `float_arithmetic` (groupe restriction, désactivé par défaut) | [@clippy2026lints] | consulté | https://clippy.rust-lang.org/master/index.html (l'ancienne adresse rust-lang.github.io/rust-clippy renvoie ici) |
| (b) option de profil Cargo : `overflow-checks` (défaut : vrai en `dev`, faux en `release` ; `test` hérite de `dev`, `bench` de `release`) | [@cargo2026profiles] | consulté | https://doc.rust-lang.org/cargo/reference/profiles.html |
| (c) chaîne d'outils par fichier : `rust-toolchain.toml`, table `[toolchain]` (`channel`, `components`, `targets`, `profile`) | [@rustup2026overrides] | consulté ; version exacte couverte par la grammaire de `channel`, sans exemple explicite | https://rust-lang.github.io/rustup/overrides.html |
| (d) interdiction de `unsafe` : lint `unsafe_code`, niveau `forbid` | [@rustc2026lintlevels] | consulté pour `forbid` ; description de `unsafe_code` non lue en texte exact ; forme `#![forbid(unsafe_code)]` non vue littéralement | https://doc.rust-lang.org/rustc/lints/levels.html ; https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html#unsafe-code |
| (d) idem par Cargo : `[lints.rust] unsafe_code = "forbid"`, héritage `[workspace.lints]` et `[lints] workspace = true` (depuis Rust 1.74) | [@cargo2026lints] | consulté | https://doc.rust-lang.org/cargo/reference/workspaces.html ; https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section |
| (f) `no_std` : contenu de `alloc::collections` (ni `HashMap` ni `HashSet`) et de `core` (ni `fs`, ni `SystemTime`, ni `Instant`) | [@rustdoc2026alloccollections], [@rustdoc2026core] | consulté (extraction), par l'assistant, non par JF ; **limites** : l'emplacement de `HashMap`, `SystemTime`, `Instant` dans `std` et le comportement de `extern crate std;` viennent de la connaissance générale de Rust (à vérifier) ; modules `io`, `os`, `process`, `random` de `core` expérimentaux (nightly) | https://doc.rust-lang.org/alloc/collections/index.html ; https://doc.rust-lang.org/core/index.html |

Ligne (e) (`disallowed_types` pour `HashMap` / `HashSet`) : sans objet depuis D1. Les entrées `clippy2026lints` et `clippy2026config` restent dans `docs/sources.bib`.

## 10. Réserves à la validation

- **Q6 version de la chaîne d'outils** (version exacte, édition, version minimale) : ouverte. Bloque `rust-toolchain.toml` et SD-T07.
- **Q7 systèmes d'exploitation et service d'intégration continue** : ouverte. Bloque SD-T08.
- **Q15 nom de la cible sans `std` et valeur du champ `resolver`** : ouverte. Bloque SD-T17.
- **Sources techniques (a) à (f)** (section 8) : toutes au statut a-verifier ; rien n'est marqué vérifié.
- **Comportement de `extern crate std;`** dans un crate `no_std` : connaissance générale de l'assistant, à vérifier.
- **Unification des fonctionnalités de Cargo** et rôle du champ `resolver` : documentation non consultée, à vérifier.
- **Compatibilité `no_std` des dépendances candidates** (SHA-256, sérialisation, tests par propriétés) : à vérifier une à une.
- **Exemples de configuration de lints non vérifiés** : `disallowed_methods`, `iter_over_hash_type`, comportement avec plusieurs fichiers de configuration, forme littérale `#![forbid(unsafe_code)]`.
