# Composant du noyau : structure du dépôt

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Fixer l'organisation du code Rust du noyau (espace de travail Cargo, crates, modules, tests), la règle de dépendance qui isole le noyau, l'outillage de vérification et la politique des dépendances externes. Rendre chacun des sept garde-fous de `docs/decisions/2026-11-21-langage-du-noyau.md` (acceptée) vérifiable par un test. Aucun code n'est écrit par cette spécification ; aucune valeur non décidée n'est tranchée (voir section 7).

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) qui la précisent |
| --- | --- | --- |
| A1, A2, A6 (noyau déterministe, entiers, journal) : rendues vérifiables par l'outillage | `docs/architecture.md` §5, §8, §12 | `docs/decisions/2026-11-21-langage-du-noyau.md` (garde-fous 1 à 7) |
| Logique séparée de l'affichage ; le noyau tourne sans interface | `CLAUDE.md` (règles non négociables) | `docs/decisions/2026-11-21-langage-du-noyau.md` |
| A12 (noyau : aucune chaîne affichable) : la structure ne place aucune chaîne affichable dans le noyau | `docs/architecture.md` §15 | `docs/decisions/2026-11-20-internationalisation.md` |
| Langue du code, conventions Rust (rustfmt, clippy) | `CLAUDE.md` | `docs/decisions/2026-11-21-conventions-rust.md` |
| Premier banc de performance G1 tôt en phase 1 (garde-fou 8) | `docs/feuille-de-route.md` (phase 1) | `docs/decisions/2026-11-21-langage-du-noyau.md` |

### 2.1 Arborescence proposée (à valider par JF)

Tous les noms de dossiers, fichiers, crates et modules sont en snake_case et en anglais. Les noms ci-dessous sont des propositions (Q1, Q2).

```text
Cargo.toml                 # espace de travail : membres, [workspace.lints], profils
Cargo.lock                 # versionné
rust-toolchain.toml        # chaîne d'outils fixée
rustfmt.toml
clippy.toml                # types et méthodes interdits (Q4 : portée)
crates/
  kernel/                  # crate bibliothèque : le noyau, sans interface
    Cargo.toml             # [lints] workspace = true
    src/
      lib.rs
      world_time/          # specs/noyau/temps-logique-et-ticks.md
      counter_random/      # specs/noyau/hasard-a-compteur.md
      journal/             # specs/noyau/journal-et-instantanes.md
      conservation/        # specs/noyau/conservation.md
      ports/               # interfaces vers l'extérieur (traits définis par le noyau)
    tests/                 # tests d'intégration du noyau (un fichier par composant)
  g1_bench/                # crate de banc G1, séparé ; dépend du noyau, jamais l'inverse
    Cargo.toml
    src/main.rs
tests/
  negative/                # fichiers volontairement fautifs, hors de tout crate (Q3)
  tools/                   # vérifications de structure (scripts ou tests), commandes explicites
regles/                    # données des règles sourcées, HORS des crates
```

Le noyau lit les données de règles par l'intermédiaire d'une interface de `ports/`, jamais par un chemin de fichier. Les fichiers de `regles/` ne sont inclus dans aucun crate.

### 2.2 Règle de dépendance

Le noyau (`kernel`) n'a aucune dépendance, directe ou transitive, vers : une interface graphique ou de terminal, le réseau, l'horloge système, le système de fichiers. Ce qui doit venir de l'extérieur (données de règles, stockage du journal et des instantanés, avance du temps) entre par des traits de `ports/` ; l'implémentation est fournie par l'appelant (banc G1, serveur, tests). Le banc G1 peut lire l'horloge pour mesurer ; le noyau, jamais (Q4).

### 2.3 Outillage

- `rust-toolchain.toml` : version exacte de la chaîne d'outils (valeur : Q6), composants `rustfmt` et `clippy`.
- `rustfmt.toml` : options standard, sans réglage non nécessaire.
- Lints dans `[workspace.lints]`, hérités par chaque crate (`[lints] workspace = true`) : `unsafe_code = "forbid"` ; `clippy::float_arithmetic = "deny"` ; types interdits configurés dans `clippy.toml`.
- Profils : `overflow-checks = true` explicite dans `[profile.release]`, et dans `[profile.bench]` (qui hérite de release) ; le profil `dev` l'active par défaut, sa valeur est aussi écrite explicitement.
- Commandes de vérification (à copier-coller) :
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo test --workspace --release --locked`

### 2.4 Dépendances externes

Règle générale : toute dépendance externe est justifiée par écrit (besoin, alternative écartée) dans une décision de `docs/decisions/`, et sa version est fixée exactement dans `Cargo.toml` (`=x.y.z`) en plus de `Cargo.lock`. Aucune dépendance n'est ajoutée sans cette justification. Les dépendances candidates sont listées en Q5 et ne sont pas tranchées.

## 3. Entrées et sorties

| Sens | Nom | Contenu (types abstraits : entier, identifiant, fait) |
| --- | --- | --- |
| entrée | spécifications `specs/noyau/*.md` | un module du noyau par spécification |
| entrée | décisions acceptées | langage, conventions, garde-fous |
| sortie | arborescence de l'espace de travail | section 2.1 |
| sortie | fichiers de configuration d'outillage | chaîne d'outils, format, lints, profils |
| sortie | commandes de vérification | section 2.3 |
| sortie | rapport de vérification de structure | succès, ou liste des violations (chemin, règle) |

## 4. Invariants

- **SD-I1** Le graphe de dépendances de `kernel` ne contient ni interface, ni réseau, ni accès à l'horloge système ou au système de fichiers.
- **SD-I2** Chaque crate du noyau hérite des lints de l'espace de travail ; aucun ne les redéfinit à un niveau plus faible.
- **SD-I3** Aucune arithmétique flottante dans le noyau.
- **SD-I4** La vérification des dépassements d'entiers est activée dans tous les profils de compilation, y compris optimisés.
- **SD-I5** Aucun `HashMap` ni `HashSet` dans le noyau.
- **SD-I6** Aucun bloc `unsafe` dans le noyau, et aucun moyen local de lever l'interdiction.
- **SD-I7** La compilation est reproductible : chaîne d'outils et versions de dépendances fixées et versionnées.
- **SD-I8** Les données de règles sont hors des crates ; les fichiers fautifs de test sont hors de tout crate compilé par défaut.
- **SD-I9** Tous les noms de dossiers, fichiers et crates sont en snake_case.
- **SD-I10** Le noyau ne dépend pas du banc G1.

## 5. Critères d'acceptation

Les tests « négatifs » utilisent les fichiers de `tests/negative/` : copiés dans une copie jetable du crate `kernel`, ils doivent faire échouer la commande indiquée (code de sortie non nul), alors que la copie sans eux la réussit. Si le fichier fautif ne fait pas échouer la vérification, le test échoue.

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `SD-T01` | garde-fou 3 (SD-I3) | Un fichier fautif réalisant une addition et une multiplication sur des `f64` fait échouer `cargo clippy ... -D warnings` sur le noyau. | négatif |
| `SD-T02` | garde-fou 1 (SD-I3) | Le produit de deux `u64` de valeur maximale, calculé en `u128`, est exact et ne déborde pas (valeur comparée à une référence écrite en entiers). | propriété |
| `SD-T03` | garde-fou 2 (SD-I4) | Un fichier de test fautif dont l'addition entière déborde à l'exécution (valeur non évaluable à la compilation) fait échouer `cargo test --release --locked` par une panique de dépassement. | négatif |
| `SD-T04` | garde-fou 2 (SD-I4) | Le `Cargo.toml` racine porte `overflow-checks = true` explicitement dans les profils `dev`, `release`, `test` et `bench`. | propriété |
| `SD-T05` | garde-fou 4 (SD-I5) | Un fichier fautif important `std::collections::HashMap`, puis un autre `HashSet`, font chacun échouer `cargo clippy ... -D warnings`. | négatif |
| `SD-T06` | garde-fou 5 (SD-I6) | Un fichier fautif contenant un bloc `unsafe` fait échouer la compilation ; un second, qui ajoute `#![allow(unsafe_code)]`, échoue aussi. | négatif |
| `SD-T07` | garde-fou 6 (SD-I7) | `rust-toolchain.toml` existe et fixe une version exacte ; `Cargo.lock` est suivi par git ; `cargo build --workspace --locked` réussit ; avec une dépendance modifiée sans mise à jour du verrou, il échoue. | propriété / négatif |
| `SD-T08` | garde-fou 7 | L'intégration continue exécute la suite de tests sur au moins deux systèmes d'exploitation (Q7) et l'empreinte du journal d'une exécution de référence (graine fixe) est identique entre eux. | métamorphique |
| `SD-T09` | garde-fou 8, SD-I10 | Le banc G1 est un crate distinct ; `cargo tree -p kernel` ne contient pas `g1_bench`. | propriété |
| `SD-T10` | règle de dépendance (SD-I1) | `cargo tree -p kernel` ne contient aucun crate de la liste interdite (interface, réseau) ; liste à fixer avec Q5. | propriété |
| `SD-T11` | règle de dépendance (SD-I1) | Un fichier fautif appelant l'horloge système, un autre ouvrant un fichier, un troisième ouvrant une connexion réseau font chacun échouer `cargo clippy ... -D warnings` (types et méthodes interdits ; Q4). | négatif |
| `SD-T12` | conventions Rust (SD-I2) | Un fichier fautif mal formaté fait échouer `cargo fmt --all --check` ; chaque `Cargo.toml` de crate du noyau contient `[lints]` avec `workspace = true`. | négatif / propriété |
| `SD-T13` | SD-I9 | Tous les chemins sous `crates/` et `tests/` correspondent à `^[a-z0-9_.]+$` (hors `Cargo.toml`, `Cargo.lock`). | propriété |
| `SD-T14` | SD-I8 | Aucun fichier de `regles/` n'est référencé par un `Cargo.toml` ou par `include!` / `include_str!` ; `tests/negative/` n'est membre d'aucun crate de l'espace de travail. | propriété |
| `SD-T15` | langue du code | Aucun caractère accentué dans les fichiers `.rs` de `crates/` (indicateur de commentaires ou d'identifiants en français ; limites : Q8). | propriété |

## 6. Cas limites

- Un lint de Clippy dont le groupe est « restriction » est désactivé par défaut : il ne s'applique que s'il est activé explicitement dans `[workspace.lints]` (SD-T01 le vérifie).
- Un fichier de test peut contenir `#![allow(...)]` : `forbid` ne peut pas être abaissé, mais `deny` le peut. Le niveau retenu pour chaque lint est donc à fixer (Q9).
- Le banc G1 mesure du temps réel et peut utiliser des flottants pour ses statistiques : il ne peut pas partager sans exception les lints du noyau (Q4).
- Les tests d'intégration (`crates/kernel/tests/`) sont compilés comme des crates distincts : ils doivent hériter des mêmes lints (SD-T12).
- Une dépendance transitive peut introduire `unsafe`, des flottants ou `HashMap` : l'interdiction vaut pour le code du dépôt, non pour le code des dépendances (Q5 : critères d'admission).
- Un dépassement d'entier détecté en exécution provoque une panique : la conduite voulue dans le noyau (panique, ou opérations vérifiées renvoyant une erreur) n'est pas tranchée (Q10).

## 7. Questions ouvertes

Chaque proposition est marquée « à valider par JF ».

- **Q1** Noms des crates. Proposition : `kernel` (noyau), `g1_bench` (banc). Le terme « noyau » est dans le glossaire ; l'équivalent anglais « kernel » doit y être ajouté avant usage dans le code. Bloque : création de `Cargo.toml`.
- **Q2** Noms des quatre modules. Proposition : `world_time`, `counter_random`, `journal`, `conservation`, plus `ports`. Chaque terme est à ajouter au glossaire. Bloque : le nom des fichiers de test.
- **Q3** Emplacement et mécanisme des fichiers fautifs. Proposition : `tests/negative/` hors de tout crate, copiés dans une copie jetable du crate par un script explicite. Alternative : un crate dédié non compilé par défaut. Bloque : SD-T01, T03, T05, T06, T11, T12.
- **Q4** Portée de `clippy.toml` et de la règle « pas d'horloge, de fichier, de réseau ». Proposition : un `clippy.toml` à la racine pour le noyau, avec exception documentée pour `g1_bench` (horloge, flottants de mesure). À vérifier : le comportement de Clippy avec plusieurs `clippy.toml` (non consulté), et l'existence de `disallowed_methods` (non vérifié, section 8). Bloque : SD-T11.
- **Q5** Dépendances candidates, sans trancher, existence et versions à vérifier : SHA-256 (par exemple `sha2`) ; sérialisation JSON (par exemple `serde`, `serde_json`), la canonicalisation (clés triées, entiers seulement) pouvant être écrite en interne ; Philox 4×64-10 (écriture interne avec vecteurs de référence, ou crate existant) ; tests par propriétés (par exemple `proptest`) ; banc de mesure (par exemple `criterion`, réservé au banc). Critères d'admission à fixer : maintenance, absence de flottant et de `unsafe` dans les chemins utilisés. Bloque : `[dependencies]`, SD-T10.
- **Q6** Version exacte de la chaîne d'outils, édition Rust, version minimale supportée. Proposition : dernière version stable au jour de création, fixée par une décision. Bloque : `rust-toolchain.toml`, SD-T07.
- **Q7** Systèmes d'exploitation de SD-T08 et service d'intégration continue. Proposition : Linux et un second système (Windows ou macOS) ; service à choisir. Bloque : SD-T08.
- **Q8** Test de la langue du code (SD-T15) : l'absence d'accents est un indicateur grossier. Proposition : le conserver comme garde-fou minimal, sans prétendre vérifier l'anglais. Bloque : SD-T15.
- **Q9** Niveau de chaque lint (`deny` ou `forbid`). Proposition : `forbid` pour `unsafe_code` ; `deny` pour `float_arithmetic` et les types interdits. Bloque : SD-T06.
- **Q10** Conduite en cas de dépassement : panique du processus, ou opérations vérifiées renvoyant une erreur. Concerne aussi `conservation.md`. Proposition : panique en test et en profil optimisé du banc, opérations vérifiées aux frontières du noyau. Bloque : SD-T03 (ce qu'il attend exactement).
- **Q11** Interdiction des types flottants `f32` / `f64` en tant que valeurs (le lint `float_arithmetic` vise l'arithmétique, pas la présence du type). Proposition : examiner si `disallowed_types` ou un autre mécanisme le permet ; non vérifié. Bloque : couverture complète de SD-I3.
- **Q12** Lint contre l'itération sur `HashMap` / `HashSet` (`iter_over_hash_type`, groupe restriction, non vérifié en texte exact) en complément de l'interdiction des types. Proposition : ne l'ajouter qu'après lecture de sa page. Bloque : rien.

## 8. Sources

Sources techniques : elles justifient une technique, jamais une règle de jeu. Toutes au statut a-verifier ; consultation par lecture de la page, le 2026-11-21.

| Point | Clé | Statut de lecture | Adresse |
| --- | --- | --- | --- |
| (a) lint sur l'arithmétique flottante : `float_arithmetic` (groupe restriction, désactivé par défaut) | [@clippy2026lints] | consulté | https://clippy.rust-lang.org/master/index.html (l'ancienne adresse rust-lang.github.io/rust-clippy renvoie ici) |
| (b) option de profil Cargo : `overflow-checks` (défaut : vrai en `dev`, faux en `release` ; `test` hérite de `dev`, `bench` de `release`) | [@cargo2026profiles] | consulté | https://doc.rust-lang.org/cargo/reference/profiles.html |
| (c) chaîne d'outils par fichier : `rust-toolchain.toml`, table `[toolchain]` (`channel`, `components`, `targets`, `profile`) | [@rustup2026overrides] | consulté ; version exacte couverte par la grammaire de `channel`, sans exemple explicite | https://rust-lang.github.io/rustup/overrides.html |
| (d) interdiction de `unsafe` : lint `unsafe_code`, niveau `forbid` | [@rustc2026lintlevels] | consulté pour `forbid` ; description de `unsafe_code` non lue en texte exact ; forme `#![forbid(unsafe_code)]` non vue littéralement | https://doc.rust-lang.org/rustc/lints/levels.html ; https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html#unsafe-code |
| (d) idem par Cargo : `[lints.rust] unsafe_code = "forbid"`, héritage `[workspace.lints]` et `[lints] workspace = true` (depuis Rust 1.74) | [@cargo2026lints] | consulté | https://doc.rust-lang.org/cargo/reference/workspaces.html ; https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section |
| (e) interdiction de `HashMap` / `HashSet` : lint `disallowed_types` (groupe style) et clé `disallowed-types` de `clippy.toml` | [@clippy2026lints], [@clippy2026config] | consulté pour le lint et la clé ; **non vérifié** : un exemple avec `std::collections::HashMap` (la page donne `BTreeMap`) ; **non vérifié** : `disallowed_methods` ; `iter_over_hash_type` non vérifié en texte exact | https://clippy.rust-lang.org/master/index.html ; https://doc.rust-lang.org/clippy/lint_configuration.html |

## 9. À reporter après validation

Aucune de ces lignes n'est modifiée avant validation par JF.

- Cette structure remplacera la ligne 25 de `docs/decisions/2026-11-21-conventions-rust.md` (« Dossiers de code : noms anglais (par exemple `src/Core`, `src/Server`, `client/` )… ») : à traiter par `/changer-decision`, après validation, par JF. La consigne mentionnait la ligne 22 ; dans le fichier actuel, c'est la ligne 25 qui contient `src/Core` et `src/Server` (la ligne 22 porte sur les échanges avec JF).
- `CLAUDE.md` (section « Organisation du dépôt » : `src/`, `tests/`) et `.claude/rules/noyau.md` (chemins `src/**`, `tests/**`) supposent une arborescence `src/` ; à réexaminer avec cette structure.
- Glossaire : termes des questions Q1 et Q2 à ajouter avant tout usage dans le code.
