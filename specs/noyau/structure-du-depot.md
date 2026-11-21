# Composant du noyau : structure du dépôt

- Statut : validé par JF le 2026-11-21, avec réserves (voir la section Réserves à la validation)
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Fixer l'organisation du code Rust du noyau (espace de travail Cargo, crates, modules, tests), la règle de dépendance qui isole le noyau, l'outillage de vérification et la politique des dépendances externes. Rendre chacun des huit garde-fous de `docs/decisions/2026-11-21-langage-du-noyau.md` (acceptée), et le garde-fou « noyau `no_std` » de `docs/decisions/2026-11-21-noyau-no-std.md` (acceptée), vérifiable par un test. Aucun code n'est écrit par cette spécification ; aucune valeur non décidée n'est tranchée (voir section 7).

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) qui la précisent |
| --- | --- | --- |
| A1, A2, A6 (noyau déterministe, entiers, journal) : rendues vérifiables par l'outillage | `docs/architecture.md` §5, §8, §12 | `docs/decisions/2026-11-21-langage-du-noyau.md` (garde-fous 1 à 7) ; `docs/decisions/2026-11-21-noyau-no-std.md` (acceptée) |
| Logique séparée de l'affichage ; le noyau tourne sans interface | `CLAUDE.md` (règles non négociables) | `docs/decisions/2026-11-21-langage-du-noyau.md` |
| A12 (noyau : aucune chaîne affichable) : la structure ne place aucune chaîne affichable dans le noyau | `docs/architecture.md` §15 | `docs/decisions/2026-11-20-internationalisation.md` |
| Langue du code, conventions Rust (rustfmt, clippy) | `CLAUDE.md` | `docs/decisions/2026-11-21-conventions-rust.md` |
| Premier banc de performance G1 tôt en phase 1 (garde-fou 8) | `docs/feuille-de-route.md` (phase 1) | `docs/decisions/2026-11-21-langage-du-noyau.md` |

### 2.1 Arborescence (noms validés par JF le 2026-11-21, Q1 et Q2)

Tous les noms de dossiers, fichiers, crates et modules sont en snake_case et en anglais. Les noms ci-dessous sont validés (Q1, Q2).

```text
Cargo.toml                 # espace de travail : membres, [workspace.lints], profils
Cargo.lock                 # versionné
rust-toolchain.toml        # chaîne d'outils fixée
rustfmt.toml
clippy.toml                # réglages de lints du noyau (Q4 : portée)
crates/
  kernel/                  # crate bibliothèque : le noyau, `#![no_std]` (core + alloc), sans interface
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

Le noyau (`kernel`) est `no_std` (`core` + `alloc`) : il n'a donc pas accès par importation directe (`use std::...`) à `std::fs`, `std::time`, `std::collections::HashMap` / `HashSet` (D1 de `docs/decisions/2026-11-21-noyau-no-std.md`, acceptée). Il n'a aucune dépendance vers une liste fixée de crates interdits (interface graphique ou de terminal, réseau). Ses dépendances, y compris transitives, doivent être compatibles `no_std` et déclarées avec `default-features = false`. Ce qui doit venir de l'extérieur (données de règles, stockage du journal et des instantanés, avance du temps) entre par des traits de `ports/` ; l'implémentation est fournie par l'appelant (banc G1, serveur, tests), qui gardent `std`. Le banc G1 peut lire l'horloge pour mesurer ; le noyau, jamais.

### 2.3 Outillage

- `rust-toolchain.toml` : version exacte de la chaîne d'outils (valeur : Q6), composants `rustfmt` et `clippy`.
- `rustfmt.toml` : options standard, sans réglage non nécessaire.
- Lints dans `[workspace.lints]`, hérités par chaque crate (`[lints] workspace = true`) : `unsafe_code = "forbid"` ; `clippy::float_arithmetic = "deny"`. Les interdictions d'horloge, de fichier, de réseau et de `HashMap` ne reposent pas sur des lints : elles résultent de `no_std` pour l'importation directe, et de SD-T17 pour `extern crate std;` (à vérifier).
- Profils : `overflow-checks = true` explicite dans `[profile.release]`, et dans `[profile.bench]` (qui hérite de release) ; le profil `dev` l'active par défaut, sa valeur est aussi écrite explicitement.
- Commandes de vérification (à copier-coller) :
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo test --workspace --locked` puis `cargo test --workspace --release --locked` (profils dev puis release)
  - `cargo build -p kernel --locked --target <cible sans std>` (nom de la cible : à vérifier, Q15). Avec `-p kernel` seul, jamais `--workspace` : les autres crates utilisent `std` (unification des fonctionnalités, voir section 6).

### 2.4 Dépendances externes

Règle générale : toute dépendance externe est justifiée par écrit (besoin, alternative écartée) dans une décision de `docs/decisions/`, et sa version est fixée exactement dans `Cargo.toml` (`=x.y.z`) en plus de `Cargo.lock`. Aucune dépendance du noyau n'est ajoutée sans cette justification ni sans compatibilité `no_std` (`default-features = false`). Les dépendances candidates sont listées en Q5 et ne sont pas tranchées.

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

- **SD-I1** `kernel` ne dépend d'aucun crate d'une liste de crates interdits (interface, réseau). Il est `no_std` : l'importation directe de `std::fs`, `std::time` ou `std::collections::HashMap` y échoue, et ses dépendances transitives sont compatibles `no_std`. `no_std` n'interdit pas à lui seul `extern crate std;` (comportement de Rust connu de l'assistant, à vérifier) : la garantie d'absence de `std` est portée par SD-T17, non par `no_std` seul ni par un lint.
- **SD-I2** Chaque crate du noyau hérite des lints de l'espace de travail ; aucun ne les redéfinit à un niveau plus faible.
- **SD-I3** Aucune arithmétique flottante dans le noyau.
- **SD-I4** La vérification des dépassements d'entiers est activée dans tous les profils de compilation, y compris optimisés.
- **SD-I5** Aucun `HashMap` ni `HashSet` dans le noyau (garanti par `no_std` : `alloc::collections` n'en contient pas).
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
| `SD-T03` | garde-fou 2 (SD-I4) | Un fichier de test fautif dont l'addition entière déborde à l'exécution (valeur non évaluable à la compilation) fait échouer `cargo test --release --locked` par une panique de dépassement (D2 : un dépassement dans un calcul interne est un bug et arrête le traitement). | négatif |
| `SD-T04` | garde-fou 2 (SD-I4) | Le `Cargo.toml` racine porte `overflow-checks = true` explicitement dans les profils `dev`, `release`, `test` et `bench`. | propriété |
| `SD-T05` | garde-fou 4 (SD-I5) | Un fichier fautif important directement `use std::collections::HashMap`, puis un autre `HashSet`, font chacun échouer la compilation du noyau `no_std`. Cas négatif distinct : un fichier avec `extern crate std;` puis l'usage de `HashMap` compile avec `no_std` seul (à vérifier) ; il n'est détecté que par SD-T17. | négatif |
| `SD-T06` | garde-fou 5 (SD-I6) | Un fichier fautif contenant un bloc `unsafe` fait échouer la compilation ; un second, qui ajoute `#![allow(unsafe_code)]`, échoue aussi. | négatif |
| `SD-T07` | garde-fou 6 (SD-I7) | `rust-toolchain.toml` existe et fixe une version exacte ; `Cargo.lock` est suivi par git ; `cargo build --workspace --locked` réussit ; avec une dépendance modifiée sans mise à jour du verrou, il échoue. | propriété / négatif |
| `SD-T08` | garde-fou 7 | L'intégration continue exécute la suite de tests sur au moins deux systèmes d'exploitation (Q7) et l'empreinte du journal d'une exécution de référence (graine fixe) est identique entre eux. | métamorphique |
| `SD-T09` | garde-fou 8, SD-I10 | Le banc G1 est un crate distinct ; `cargo tree -p kernel` ne contient pas `g1_bench`. | propriété |
| `SD-T10` | règle de dépendance (SD-I1) | `cargo tree -p kernel` ne contient aucun crate de la liste interdite (interface, réseau) ; liste à fixer avec Q5. | propriété |
| `SD-T11` | règle de dépendance (SD-I1) | Un fichier fautif important directement (`use std::...`) l'horloge système, un autre ouvrant un fichier, un troisième ouvrant une connexion réseau font chacun échouer la compilation du noyau `no_std`. Le contournement par `extern crate std;` n'est pas couvert ici mais par SD-T17. | négatif |
| `SD-T12` | conventions Rust (SD-I2) | Un fichier fautif mal formaté fait échouer `cargo fmt --all --check` ; chaque `Cargo.toml` de crate du noyau contient `[lints]` avec `workspace = true`. | négatif / propriété |
| `SD-T13` | SD-I9 | Tous les chemins sous `crates/` et `tests/` correspondent à `^[a-z0-9_.]+$` (hors `Cargo.toml`, `Cargo.lock`). | propriété |
| `SD-T14` | SD-I8 | Aucun fichier de `regles/` n'est référencé par un `Cargo.toml` ou par `include!` / `include_str!` ; `tests/negative/` n'est membre d'aucun crate de l'espace de travail. | propriété |
| `SD-T15` | langue du code | Aucun caractère accentué dans les fichiers `.rs` de `crates/` (indicateur de commentaires ou d'identifiants en français ; limites : Q8). Les données de test non ASCII (JSON canonique, chaînes non normalisées) sont écrites par échappement `\u{...}`, jamais en clair. | propriété |
| `SD-T16` | A12 (aucune chaîne affichable dans le noyau) | Toute chaîne littérale du code non-test de `crates/kernel/src/`, y compris les messages de panique (`expect`, `panic!`, `unreachable!`), correspond à un identifiant (motif `^[a-z0-9_.:-]+$`, par exemple `conservation.overflow`). Limites : heuristique ; un message de panique est un identifiant, non une phrase pour l'utilisateur, et n'est pas traduit ; une phrase en minuscules sans espace passe ; un identifiant peut être affiché par l'appelant ; les chaînes construites à l'exécution ne sont pas vues. | propriété (heuristique) |
| `SD-T17` | garde-fou « noyau `no_std` » (SD-I1) | Le noyau se compile pour une cible sans bibliothèque standard (nom de la cible : à vérifier, Q15), avec `cargo build -p kernel` seul (pas `--workspace`), ce qui prouve l'absence de dépendance à `std`, y compris `extern crate std;`, directe ou transitive. | propriété |
| `SD-T18` | D2 (refus aux frontières, Q13, Q16) | Pour une valeur venue d'un joueur ou d'une règle qui ferait déborder une opération (par exemple un montant maximal ajouté à un solde, ou un montant ordinaire vers un compte presque plein), le noyau renvoie un refus et l'état (empreinte d'état) est identique avant et après. Observation attendue : le refus figure dans le journal de sécurité et pas dans le journal de la région, et la relecture du journal de la région est identique avec ou sans le refus. | propriété |

## 6. Cas limites

- Un lint de Clippy dont le groupe est « restriction » est désactivé par défaut : il ne s'applique que s'il est activé explicitement dans `[workspace.lints]` (SD-T01 le vérifie).
- Un fichier de test peut contenir `#![allow(...)]` : `forbid` ne peut pas être abaissé, mais `deny` le peut. Le niveau retenu pour chaque lint est donc à fixer (Q9).
- Le banc G1 mesure du temps réel et peut utiliser des flottants pour ses statistiques : il ne peut pas partager sans exception les lints du noyau (Q4).
- Les tests d'intégration (`crates/kernel/tests/`) sont compilés comme des crates distincts : ils doivent hériter des mêmes lints (SD-T12).
- Une dépendance transitive peut introduire `unsafe` ou des flottants : l'interdiction vaut pour le code du dépôt, non pour le code des dépendances (Q5 : critères d'admission). Une dépendance qui requiert `std` ne se compile pas dans le noyau (SD-T17).
- Dépassement d'entier (D2, frontière validée par JF le 2026-11-21, Q16) : refusé si la cause est une action d'un joueur ou une valeur de règle, y compris en combinaison avec l'état (montant ordinaire vers un compte presque plein ; état inchangé, SD-T18) ; panique si la cause est une erreur de logique interne (SD-T03). Définition de la frontière : Q16. Où consigner le refus : Q13.
- Unification des fonctionnalités de Cargo : en compilant tout l'espace de travail, une fonctionnalité `std` activée par un autre crate peut être activée aussi pour une dépendance du noyau ; la compilation sans `std` se fait donc avec `-p kernel` seul. À vérifier : documentation non consultée.
- Le champ `resolver` doit être explicite dans le `Cargo.toml` racine (un espace de travail virtuel n'en déduit pas de l'édition) : à vérifier, documentation non consultée (Q15).
- Une panique est possible dans un noyau `no_std` : la stratégie de panique (arrêt ou déroulement) n'est pas fixée ici.

## 7. Questions ouvertes

Chaque question porte son état : validée par JF (en bloc), fermée par décision de JF, ou ouverte (Q6, Q7, Q15, reprises en section 10).

- **Q1** (validée par JF le 2026-11-21, en bloc) Noms des crates. Proposition : `kernel` (noyau), `g1_bench` (banc). Le terme « noyau » est dans le glossaire ; l'équivalent anglais « kernel » doit y être ajouté avant usage dans le code. Bloque : création de `Cargo.toml`.
- **Q2** (validée par JF le 2026-11-21, en bloc) Noms des quatre modules. Proposition : `world_time`, `counter_random`, `journal`, `conservation`, plus `ports`. Chaque terme est à ajouter au glossaire. Bloque : le nom des fichiers de test.
- **Q3** (validée par JF le 2026-11-21, en bloc) Emplacement et mécanisme des fichiers fautifs. Proposition : `tests/negative/` hors de tout crate, copiés dans une copie jetable du crate par un script explicite. Alternative : un crate dédié non compilé par défaut. Bloque : SD-T01, T03, T05, T06, T11, T12.
- **Q4** (validée par JF le 2026-11-21, en bloc) Portée de `clippy.toml` et des lints du noyau, réduite à ce qui reste : `float_arithmetic` pour le noyau, avec exception documentée pour `g1_bench` (flottants de mesure). Les interdictions d'horloge, de fichier, de réseau relèvent de `no_std` (D1). À vérifier : le comportement des lints avec plusieurs fichiers de configuration (non consulté). Bloque : SD-T01.
- **Q5** (validée par JF le 2026-11-21, en bloc) Dépendances candidates, sans trancher, existence et versions à vérifier : SHA-256 (par exemple `sha2`) ; sérialisation JSON (par exemple `serde`, `serde_json`), la canonicalisation (clés triées, entiers seulement) pouvant être écrite en interne ; Philox 4×64-10 (écriture interne avec vecteurs de référence, ou crate existant) ; tests par propriétés (par exemple `proptest`) ; banc de mesure (par exemple `criterion`, réservé au banc). Critère d'admission proposé : compatible `no_std` (`default-features = false`), sans flottant ni `unsafe` dans les chemins utilisés ; maintenance à apprécier. Le banc `criterion` (std) reste réservé à `g1_bench`. Bloque : `[dependencies]`, SD-T10.
- **Q6** (ouverte, réserve) Version exacte de la chaîne d'outils, édition Rust, version minimale supportée. Proposition : dernière version stable au jour de création, fixée par une décision. Bloque : `rust-toolchain.toml`, SD-T07.
- **Q7** (ouverte, réserve) Systèmes d'exploitation de SD-T08 et service d'intégration continue. Proposition : Linux et un second système (Windows ou macOS) ; service à choisir. Bloque : SD-T08.
- **Q8** (validée par JF le 2026-11-21, en bloc) Test de la langue du code (SD-T15) : l'absence d'accents est un indicateur grossier. Proposition : le conserver comme garde-fou minimal, sans prétendre vérifier l'anglais ; les données de test non ASCII sont écrites par échappement `\u{...}`, ce qui évite l'exception (adopté dans SD-T15). Bloque : SD-T15.
- **Q9** (validée par JF le 2026-11-21, en bloc) Niveau de chaque lint (`deny` ou `forbid`). Proposition : `forbid` pour `unsafe_code` ; `deny` pour `float_arithmetic`. Bloque : SD-T06.
- **Q10** Conduite en cas de dépassement : fermée par décision de JF du 2026-11-21 (D2, `docs/decisions/2026-11-21-noyau-no-std.md`, acceptée). Refus aux frontières du noyau, état inchangé ; panique pour un dépassement dans un calcul interne (bug).
- **Q11** (validée par JF le 2026-11-21, en bloc) Interdiction des types flottants `f32` / `f64` en tant que valeurs : `float_arithmetic` vise l'arithmétique, pas la présence du type, et `core` contient ces types. Proposition : accepter cette limite (SD-T01 ne couvre que l'arithmétique), sauf mécanisme vérifié. Bloque : couverture complète de SD-I3.
- **Q12** Fermée par D1 : sans `HashMap` ni `HashSet` dans un noyau `no_std`, un lint d'itération sur types à hachage est sans objet.
- **Q13** (fermée par décision de JF le 2026-11-21) Où consigner un refus aux frontières (D2) ? Réponse : le refus est consigné dans le journal de sécurité, à part, non rejoué (JI-I6) ; le joueur est informé du refus dans tous les cas. Précise SD-T18.
- **Q14** (fermée par décision de JF le 2026-11-21) La suite de tests s'exécute-t-elle en profil dev et en profil release ? Réponse : oui, dans les deux profils (section 2.3).
- **Q15** (ouverte, réserve) Nom de la cible de compilation sans `std` pour SD-T17 : à vérifier (documentation de `rustup` et de la plateforme de cibles de Rust, non consultée). Ajouter : valeur du champ `resolver` du `Cargo.toml` racine (proposition : explicite, version moderne ; à vérifier, documentation non consultée). Bloque : SD-T17.
- **Q16** (fermée par décision de JF le 2026-11-21) Frontière du refus et de la panique (D2). Réponse : un dépassement dont la cause est une action d'un joueur ou une valeur de règle (y compris combiné à l'état) est un refus : l'ordre est refusé, rien ne bouge ; la panique reste réservée à une erreur de logique interne.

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

## 9. À reporter après validation

- L'acceptation de la décision `docs/decisions/2026-11-21-noyau-no-std.md` (statut : acceptée) précède la validation de cette spécification.
Aucune de ces lignes n'est modifiée avant validation par JF.

- Cette structure remplacera la ligne 25 de `docs/decisions/2026-11-21-conventions-rust.md` (« Dossiers de code : noms anglais (par exemple `src/Core`, `src/Server`, `client/` )… ») : à traiter par `/changer-decision`, après validation, par JF. La consigne mentionnait la ligne 22 ; dans le fichier actuel, c'est la ligne 25 qui contient `src/Core` et `src/Server` (la ligne 22 porte sur les échanges avec JF).
- `CLAUDE.md` (section « Organisation du dépôt » : `src/`, `tests/`) et `.claude/rules/noyau.md` (chemins `src/**`, `tests/**`) supposent une arborescence `src/` ; à réexaminer avec cette structure.
- `specs/noyau/conservation.md`, cas limite « montants maximaux » (débordement à l'addition) : à compléter par le refus aux frontières (D2, SD-T18). Aucune autre spécification validée n'est modifiée.
- Glossaire : termes des questions Q1 et Q2 à ajouter avant tout usage dans le code.

## 10. Réserves à la validation

- **Q6 version de la chaîne d'outils** (version exacte, édition, version minimale) : ouverte. Bloque `rust-toolchain.toml` et SD-T07.
- **Q7 systèmes d'exploitation et service d'intégration continue** : ouverte. Bloque SD-T08.
- **Q15 nom de la cible sans `std` et valeur du champ `resolver`** : ouverte. Bloque SD-T17.
- **Sources techniques (a) à (f)** (section 8) : toutes au statut a-verifier ; rien n'est marqué vérifié.
- **Comportement de `extern crate std;`** dans un crate `no_std` : connaissance générale de l'assistant, à vérifier.
- **Unification des fonctionnalités de Cargo** et rôle du champ `resolver` : documentation non consultée, à vérifier.
- **Compatibilité `no_std` des dépendances candidates** (SHA-256, sérialisation, tests par propriétés) : à vérifier une à une.
- **Exemples de configuration de lints non vérifiés** : `disallowed_methods`, `iter_over_hash_type`, comportement avec plusieurs fichiers de configuration, forme littérale `#![forbid(unsafe_code)]`.
