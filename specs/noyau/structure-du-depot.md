# Composant du noyau : structure du dépôt

- Statut : validé par JF le 2026-11-21, avec réserves ; découpé le 2026-11-23 (l'outillage est déplacé dans `specs/noyau/outillage-du-depot.md`, sans changement d'exigence, d'identifiant ni de critère)
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Fixer l'organisation du code Rust du noyau (espace de travail Cargo, crates, modules, tests) et la règle de dépendance qui isole le noyau. L'outillage de vérification et la politique des dépendances externes sont dans `specs/noyau/outillage-du-depot.md`. Aucun code n'est écrit par cette spécification ; aucune valeur non décidée n'est tranchée (voir section 7).

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) qui la précisent |
| --- | --- | --- |
| Logique séparée de l'affichage ; le noyau tourne sans interface | `CLAUDE.md` (règles non négociables) | `docs/decisions/2026-11-21-langage-du-noyau.md` |
| A12 (noyau : aucune chaîne affichable) : la structure ne place aucune chaîne affichable dans le noyau | `docs/architecture.md` §15 | `docs/decisions/2026-11-20-internationalisation.md` |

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
  world_db/                # données du monde dans PostgreSQL (specs/noyau/stockage-du-monde-postgresql.md) ; ni le noyau ni le chargeur n'en dépendent
tests/
  negative/                # fichiers volontairement fautifs, hors de tout crate (Q3)
  tools/                   # vérifications de structure (scripts ou tests), commandes explicites
regles/                    # données des règles sourcées, HORS des crates
client/                    # client Godot, hors de l'espace de travail Rust (specs/noyau/client-panneaux.md)
```

Le noyau lit les données de règles par l'intermédiaire d'une interface de `ports/`, jamais par un chemin de fichier. Les fichiers de `regles/` ne sont inclus dans aucun crate.

### 2.2 Règle de dépendance

Le noyau (`kernel`) est `no_std` (`core` + `alloc`) : il n'a donc pas accès par importation directe (`use std::...`) à `std::fs`, `std::time`, `std::collections::HashMap` / `HashSet` (D1 de `docs/decisions/2026-11-21-noyau-no-std.md`, acceptée). Il n'a aucune dépendance vers une liste fixée de crates interdits (interface graphique ou de terminal, réseau). Ses dépendances, y compris transitives, doivent être compatibles `no_std` et déclarées avec `default-features = false`. Ce qui doit venir de l'extérieur (données de règles, stockage du journal et des instantanés, avance du temps) entre par des traits de `ports/` ; l'implémentation est fournie par l'appelant (banc G1, serveur, tests), qui gardent `std`. Le banc G1 peut lire l'horloge pour mesurer ; le noyau, jamais.

Le 2026-12-22, JF valide `serde_json` avec la seule fonctionnalité `alloc` et les fonctionnalités par défaut désactivées, pour lire les plans de lieux déjà enregistrés. Le garde TL-T02/JI-T07 vérifie les trois dépendances directes autorisées (`serde`, `sha2`, `serde_json`) et leur configuration. La compilation sur la cible sans `std` (SD-T17) reste exigée : aucune horloge, aucun accès fichier ou réseau, aucun générateur global de hasard n'est introduit par ce choix.

## 3. Entrées et sorties

| Sens | Nom | Contenu (types abstraits : entier, identifiant, fait) |
| --- | --- | --- |
| entrée | spécifications `specs/noyau/*.md` | un module du noyau par spécification |
| entrée | décisions acceptées | langage, conventions, garde-fous |
| sortie | arborescence de l'espace de travail | section 2.1 |
| sortie | fichiers de configuration d'outillage | chaîne d'outils, format, lints, profils |
| sortie | commandes de vérification | `specs/noyau/outillage-du-depot.md`, section 2.1 |
| sortie | rapport de vérification de structure | succès, ou liste des violations (chemin, règle) |

## 4. Invariants

- **SD-I1** `kernel` ne dépend d'aucun crate d'une liste de crates interdits (interface, réseau). Il est `no_std` : l'importation directe de `std::fs`, `std::time` ou `std::collections::HashMap` y échoue, et ses dépendances transitives sont compatibles `no_std`. `no_std` n'interdit pas à lui seul `extern crate std;` (comportement de Rust connu de l'assistant, à vérifier) : la garantie d'absence de `std` est portée par SD-T17, non par `no_std` seul ni par un lint.
- **SD-I5** Aucun `HashMap` ni `HashSet` dans le noyau (garanti par `no_std` : `alloc::collections` n'en contient pas).
- **SD-I8** Les données de règles sont hors des crates ; les fichiers fautifs de test sont hors de tout crate compilé par défaut.
- **SD-I9** Tous les noms de dossiers, fichiers et crates sont en snake_case.
- **SD-I10** Le noyau ne dépend pas du banc G1.

Les invariants SD-I2, SD-I3, SD-I4, SD-I6 et SD-I7 sont dans `specs/noyau/outillage-du-depot.md`.

## 5. Critères d'acceptation

Les tests « négatifs » utilisent les fichiers de `tests/negative/` : copiés dans une copie jetable du crate `kernel`, ils doivent faire échouer la commande indiquée (code de sortie non nul), alors que la copie sans eux la réussit. Si le fichier fautif ne fait pas échouer la vérification, le test échoue.

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `SD-T05` | garde-fou 4 (SD-I5) | Un fichier fautif important directement `use std::collections::HashMap`, puis un autre `HashSet`, font chacun échouer la compilation du noyau `no_std`. Cas négatif distinct : un fichier avec `extern crate std;` puis l'usage de `HashMap` compile avec `no_std` seul (à vérifier) ; il n'est détecté que par SD-T17. | négatif |
| `SD-T09` | garde-fou 8, SD-I10 | Le banc G1 est un crate distinct ; `cargo tree -p kernel` ne contient pas `g1_bench`. | propriété |
| `SD-T10` | règle de dépendance (SD-I1) | `cargo tree -p kernel` ne contient aucun crate de la liste interdite (interface, réseau) ; liste à fixer avec Q5. | propriété |
| `SD-T11` | règle de dépendance (SD-I1) | Un fichier fautif important directement (`use std::...`) l'horloge système, un autre ouvrant un fichier, un troisième ouvrant une connexion réseau font chacun échouer la compilation du noyau `no_std`. Le contournement par `extern crate std;` n'est pas couvert ici mais par SD-T17. | négatif |
| `SD-T13` | SD-I9 | Tous les chemins sous `crates/` et `tests/` correspondent à `^[a-z0-9_.]+$` (hors `Cargo.toml`, `Cargo.lock`). | propriété |
| `SD-T14` | SD-I8 | Aucun fichier de `regles/` n'est référencé par un `Cargo.toml` ou par `include!` / `include_str!` ; `tests/negative/` n'est membre d'aucun crate de l'espace de travail. | propriété |
| `SD-T15` | langue du code | Aucun caractère accentué dans les fichiers `.rs` de `crates/` (indicateur de commentaires ou d'identifiants en français ; limites : Q8). Les données de test non ASCII (JSON canonique, chaînes non normalisées) sont écrites par échappement `\u{...}`, jamais en clair. | propriété |
| `SD-T16` | A12 (aucune chaîne affichable dans le noyau) | Toute chaîne littérale du code non-test de `crates/kernel/src/`, y compris les messages de panique (`expect`, `panic!`, `unreachable!`), correspond à un identifiant (motif `^[a-z0-9_.:-]+$`, par exemple `conservation.overflow`). Limites : heuristique ; un message de panique est un identifiant, non une phrase pour l'utilisateur, et n'est pas traduit ; une phrase en minuscules sans espace passe ; un identifiant peut être affiché par l'appelant ; les chaînes construites à l'exécution ne sont pas vues. | propriété (heuristique) |
| `SD-T18` | D2 (refus aux frontières, Q13, Q16) | Pour une valeur venue d'un joueur ou d'une règle qui ferait déborder une opération (par exemple un montant maximal ajouté à un solde, ou un montant ordinaire vers un compte presque plein), le noyau renvoie un refus et l'état (empreinte d'état) est identique avant et après. Observation attendue : le refus figure dans le journal de sécurité et pas dans le journal de la région, et la relecture du journal de la région est identique avec ou sans le refus. | propriété |

Les tests SD-T01 à SD-T04, SD-T06 à SD-T08, SD-T12 et SD-T17 sont dans `specs/noyau/outillage-du-depot.md`.

## 6. Cas limites

- Dépassement d'entier (D2, frontière validée par JF le 2026-11-21, Q16) : refusé si la cause est une action d'un joueur ou une valeur de règle, y compris en combinaison avec l'état (montant ordinaire vers un compte presque plein ; état inchangé, SD-T18) ; panique si la cause est une erreur de logique interne (SD-T03). Définition de la frontière : Q16. Où consigner le refus : Q13.

Les autres cas limites (lints, profils, unification des fonctionnalités, `resolver`, panique) sont dans `specs/noyau/outillage-du-depot.md`.

## 7. Questions ouvertes

Chaque question porte son état : validée par JF (en bloc), ou fermée par décision de JF. Les questions Q4, Q5, Q6, Q7, Q9, Q11, Q12, Q14 et Q15 sont dans `specs/noyau/outillage-du-depot.md`.

- **Q1** (validée par JF le 2026-11-21, en bloc) Noms des crates. Proposition : `kernel` (noyau), `g1_bench` (banc). Le terme « noyau » est dans le glossaire ; l'équivalent anglais « kernel » doit y être ajouté avant usage dans le code. Bloque : création de `Cargo.toml`.
- **Q2** (validée par JF le 2026-11-21, en bloc) Noms des quatre modules. Proposition : `world_time`, `counter_random`, `journal`, `conservation`, plus `ports`. Chaque terme est à ajouter au glossaire. Bloque : le nom des fichiers de test.
- **Q3** (validée par JF le 2026-11-21, en bloc) Emplacement et mécanisme des fichiers fautifs. Proposition : `tests/negative/` hors de tout crate, copiés dans une copie jetable du crate par un script explicite. Alternative : un crate dédié non compilé par défaut. Bloque : SD-T01, T03, T05, T06, T11, T12.
- **Q8** (validée par JF le 2026-11-21, en bloc) Test de la langue du code (SD-T15) : l'absence d'accents est un indicateur grossier. Proposition : le conserver comme garde-fou minimal, sans prétendre vérifier l'anglais ; les données de test non ASCII sont écrites par échappement `\u{...}`, ce qui évite l'exception (adopté dans SD-T15). Bloque : SD-T15.
- **Q10** Conduite en cas de dépassement : fermée par décision de JF du 2026-11-21 (D2, `docs/decisions/2026-11-21-noyau-no-std.md`, acceptée). Refus aux frontières du noyau, état inchangé ; panique pour un dépassement dans un calcul interne (bug).
- **Q13** (fermée par décision de JF le 2026-11-21) Où consigner un refus aux frontières (D2) ? Réponse : le refus est consigné dans le journal de sécurité, à part, non rejoué (JI-I6) ; le joueur est informé du refus dans tous les cas. Précise SD-T18.
- **Q16** (fermée par décision de JF le 2026-11-21) Frontière du refus et de la panique (D2). Réponse : un dépassement dont la cause est une action d'un joueur ou une valeur de règle (y compris combiné à l'état) est un refus : l'ordre est refusé, rien ne bouge ; la panique reste réservée à une erreur de logique interne.

## 9. À reporter après validation

- L'acceptation de la décision `docs/decisions/2026-11-21-noyau-no-std.md` (statut : acceptée) précède la validation de cette spécification.
Aucune de ces lignes n'est modifiée avant validation par JF.

- Cette structure remplacera la ligne 25 de `docs/decisions/2026-11-21-conventions-rust.md` (« Dossiers de code : noms anglais (par exemple `src/Core`, `src/Server`, `client/` )… ») : à traiter par `/changer-decision`, après validation, par JF. La consigne mentionnait la ligne 22 ; dans le fichier actuel, c'est la ligne 25 qui contient `src/Core` et `src/Server` (la ligne 22 porte sur les échanges avec JF).
- `CLAUDE.md` (section « Organisation du dépôt » : `src/`, `tests/`) et `.claude/rules/noyau.md` (chemins `src/**`, `tests/**`) supposent une arborescence `src/` ; à réexaminer avec cette structure.
- `specs/noyau/conservation.md`, cas limite « montants maximaux » (débordement à l'addition) : à compléter par le refus aux frontières (D2, SD-T18). Aucune autre spécification validée n'est modifiée.
- Glossaire : termes des questions Q1 et Q2 à ajouter avant tout usage dans le code.

## 10. Réserves à la validation

Les réserves Q6, Q7 et Q15, les sources techniques, le comportement de `extern crate std;`, l'unification des fonctionnalités de Cargo, la compatibilité `no_std` des dépendances et les exemples de lints non vérifiés sont dans `specs/noyau/outillage-du-depot.md`. Aucune réserve ne reste propre à cette spécification.
