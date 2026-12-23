#!/usr/bin/env bash
# Verification by levels (docs/decisions/2026-12-17-verification-par-niveaux.md):
# - `intermediate` (default, at every commit): targeted on the modified files (format, lints and
#   tests of the modified crates, Godot suites only if client/ or tools/system_map changed, each
#   guard only if the files it watches changed; the kernel guards run at every change of
#   crates/kernel);
# - `full` (merge into main, and on request): everything, duration guarantees in release included;
# - `wip` (on request only): the @wip acceptance scenarios, which measure progress and never block;
# - `quick`: format, compilation and unit tests of the modified crates.
# No guard is removed, only its cadence changes; a failure is never masked.
# Never masks a failure. Prints the number of tests of each suite.
# Runs every check even after a failure, then lists all the failures and exits 1 if there was
# any (plan of 2026-12-03, docs/feuille-de-route.md, step 6): one failure never hides the others.
# Run from anywhere: bash tools/verifier.sh
set -uo pipefail
cd "$(dirname "$0")/.."

mode="${1:-intermediate}"
case "$mode" in
  quick|intermediate|full|wip) ;;
  *)
    echo "Usage: bash tools/verifier.sh [intermediate|full|quick|wip]" >&2
    exit 2
    ;;
esac

# Load cargo if installed under $HOME (non-interactive shells do not).
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
# Mocodo is installed under ~/.local/bin (pip --user).
[ -d "$HOME/.local/bin" ] && PATH="$HOME/.local/bin:$PATH"

# No test run below may meet a database (BS-I4, BS-T03): the PostgreSQL measure is run by hand only.
# The bench reads its PostgreSQL configuration under $XDG_CONFIG_HOME: an empty directory hides the one of the machine.
XDG_CONFIG_HOME="$(mktemp -d)"
export XDG_CONFIG_HOME

# Every failure is printed where it happens and recorded for the final summary.
failures=()
fail() { echo "$1"; failures+=("$1"); }
# A guard script: its own output is kept, its failure is recorded.
guard() {
  local label="garde : $*"
  local start end code
  start=$(date +%s%3N)
  bash "$@"
  code=$?
  end=$(date +%s%3N)
  record_duration "$label" "$((end - start))"
  [ "$code" -eq 0 ] || fail "ECHEC $label"
  return 0
}

# Durations are printed immediately and summarized at the end. Milliseconds are
# used because the short checks are useful when tuning the development modes.
durations=()
record_duration() {
  local label="$1"
  local elapsed="$2"
  durations+=("$elapsed"$'\t'"$label")
  printf 'Durée : %s : %ss\n' "$label" "$(LC_ALL=C awk "BEGIN { printf \"%.3f\", $elapsed / 1000 }")"
}
run_checked() {
  local label="$1"
  shift
  local start end code
  start=$(date +%s%3N)
  "$@"
  code=$?
  end=$(date +%s%3N)
  record_duration "$label" "$((end - start))"
  [ "$code" -eq 0 ] || fail "ECHEC $label"
  return 0
}
run_shell_checked() {
  local label="$1"
  local command="$2"
  local start end code
  start=$(date +%s%3N)
  bash -c "$command"
  code=$?
  end=$(date +%s%3N)
  record_duration "$label" "$((end - start))"
  [ "$code" -eq 0 ] || fail "ECHEC $label"
  return 0
}
timed_capture() {
  local label="$1"
  shift
  local start end
  start=$(date +%s%3N)
  CAPTURED_OUTPUT=$("$@" 2>&1)
  CAPTURED_STATUS=$?
  end=$(date +%s%3N)
  record_duration "$label" "$((end - start))"
  return 0
}
print_duration_summary() {
  local total=0 line elapsed label
  for line in "${durations[@]}"; do
    elapsed="${line%%$'\t'*}"
    total=$((total + elapsed))
  done
  echo
  echo "Durées des contrôles ($mode) :"
  while IFS=$'\t' read -r elapsed label; do
    [ -n "$label" ] && printf '  %8ss  %s\n' "$(LC_ALL=C awk "BEGIN { printf \"%.3f\", $elapsed / 1000 }")" "$label"
  done < <(printf '%s\n' "${durations[@]}" | sort -t $'\t' -k1,1nr)
  printf '  %8ss  total mesuré\n' "$(LC_ALL=C awk "BEGIN { printf \"%.3f\", $total / 1000 }")"
}

changed_file_list="$(git status --porcelain | sed -E 's/^.. //')"
changed_files() {
  printf '%s\n' "$changed_file_list"
}
has_changed() {
  # Do not use grep -q here: with pipefail it can close the pipe early and
  # turn git/sed's SIGPIPE into a false "no change".
  changed_files | grep -E "$1" >/dev/null
}
changed_packages() {
  local manifest root package
  while IFS= read -r manifest; do
    root="${manifest%/Cargo.toml}"
    package="$(sed -n 's/^name = "\(.*\)"/\1/p' "$manifest" | head -n1)"
    [ -n "$package" ] && has_changed "^${root}/" && echo "$package"
  done < <(find crates -maxdepth 2 -name Cargo.toml | sort)
}
changed_test_targets() {
  # A direct file crates/<crate>/tests/<name>.rs is a target; a file of a subdirectory
  # crates/<crate>/tests/<dir>/... is a module, its targets are the direct files declaring `mod <dir>`.
  local file package rest target dir user
  while IFS= read -r file; do
    case "$file" in
      crates/*/tests/*.rs)
        package="${file#crates/}"
        package="${package%%/*}"
        rest="${file#crates/$package/tests/}"
        if [[ "$rest" == */* ]]; then
          dir="${rest%%/*}"
          for user in crates/"$package"/tests/*.rs; do
            [ -f "$user" ] && grep -qE "^[[:space:]]*(pub )?mod $dir\b" "$user" \
              && echo "$package"$'\t'"$(basename "$user" .rs)"
          done
        else
          echo "$package"$'\t'"${rest%.rs}"
        fi
        ;;
    esac
  done < <(changed_files) | grep -vE $'\t(acceptance|duration)$' | sort -u
}

# 2a. System map (specs/noyau/carte-affichage.md, section 7): Godot 4.7.2 is required, its absence fails.
# The exit status alone is not trusted: the success marker is required and no script error is accepted.
godot_suite() { # $1 = project path or suite name, $2 = success marker, $3 = label
  local out
  local component
  component="test-client"
  [ "$1" = "tools/system_map" ] && component="test-map"
  [ "$1" = "controls" ] && component="test-controls"
  local start end code
  start=$(date +%s%3N)
  out=$(XDG_DATA_HOME="$XDG_CONFIG_HOME" timeout 120 python3 tools/local_logs.py "$component" 2>&1)
  code=$?
  end=$(date +%s%3N)
  record_duration "$3 : Godot" "$((end - start))"
  if [ "$code" -eq 0 ] \
    && grep -q "^$2\$" <<<"$out" && ! grep -qE 'SCRIPT ERROR|Parse Error' <<<"$out"; then
    echo "$3 : Godot $godot_version, tests réussis"
    if grep -qE 'were leaked|resources still in use' <<<"$out"; then
      echo "$3 : avertissement de ressources Godot à la fermeture (voir logs/$component-*.log)"
    fi
  else
    echo "$out"; fail "ECHEC $3 : tests Godot"
  fi
}
godot_version=""
run_godot_suites() {
if ! command -v godot >/dev/null 2>&1; then
  fail "ECHEC carte : commande « godot » introuvable (Godot 4.7.2 attendu)"
else
  godot_version=$(godot --version 2>/dev/null || true)
  case "$godot_version" in
    4.7.2.*)
      godot_suite tools/system_map 'system_map tests: OK' Carte
      # 2b. Client panels (specs/noyau/client-panneaux.md, section 5), same Godot version.
      godot_suite client 'client tests: OK' Client
      # The player's keys and mouse, sent through the window of the real scene.
      godot_suite controls 'game controls: 0 failures' Commandes
      run_checked "tests client isolés" env XDG_DATA_HOME="$XDG_CONFIG_HOME" \
        python3 tools/client_standalone_tests.py
      ;;
    *) fail "ECHEC carte : Godot 4.7.2 attendu, version trouvée : « $godot_version »" ;;
  esac
fi
}

# Guards, each run only if a file it watches changed (V2); `full` runs them all, see below.
guard_if() { # $1 = regex of watched files, then the guard command
  local watched="$1"
  shift
  if has_changed "$watched"; then
    case "$1" in
      *.py) run_checked "garde : $1" python3 "$@" ;;
      *) guard "$@" ;;
    esac
  fi
}
run_conditional_guards() {
  guard_if '^(crates/|schemas/toy/|tests/toy-world/|specs/noyau/monde-jouet\.md)' tools/garde_monde_jouet.sh
  guard_if '^(crates/(g1_bench|kernel|toy-world)/|tests/g1-bench/)' tools/garde_banc.sh
  guard_if '^(crates/|tests/|tools/verifier\.sh|specs/noyau/banc-g1-stockage)' tools/garde_stockage.sh
  guard_if '^\.github/workflows/' tools/garde_ci_rust.sh
  guard_if '^(rust-toolchain\.toml|Cargo\.(toml|lock)|crates/[^/]+/Cargo\.toml|\.github/workflows/)' tools/garde_outillage.sh
  guard_if '^(crates/kernel/|tests/negative/|rust-toolchain\.toml|rustfmt\.toml|Cargo\.(toml|lock)|tools/garde_lints\.sh)' tools/garde_lints.sh
  guard_if '^(CLAUDE\.md|docs/|specs/|regles/|schemas/|crates/[^/]+/Cargo\.toml)' tools/garde_fichiers_suivis.py
  if has_changed '^(crates/kernel/|Cargo\.(toml|lock))'; then
    if cargo tree -p kernel 2>&1 | grep -q g1_bench; then
      fail "ECHEC BG-T02 : le noyau dépend de g1_bench"
    else
      echo "Dépendances : le noyau ne dépend pas de g1_bench (BG-T02) OK"
    fi
  fi
}

run_quick() {
  run_checked "formatage Rust" cargo fmt --all --check
  run_checked "compilation Rust" cargo check --workspace
  local packages package
  local -a package_args=()
  packages="$(changed_packages || true)"
  if [ -n "$packages" ]; then
    while IFS= read -r package; do
      [ -n "$package" ] || continue
      package_args+=(-p "$package")
    done <<<"$packages"
    run_checked "tests unitaires ciblés Rust : $packages" cargo test "${package_args[@]}" --lib --no-fail-fast
  else
    echo "Tests ciblés Rust : aucun crate modifié"
  fi
  if has_changed '^(observatory/|tests/observatory_test.py$)'; then
    run_checked "tests ciblés observatoire Python" env PYTHONPATH=. python3 tests/observatory_test.py
  fi
  print_duration_summary
  [ "${#failures[@]}" -eq 0 ]
}

run_intermediate() {
  run_checked "formatage Rust" cargo fmt --all --check
  local packages package
  local -a package_args=()
  packages="$(changed_packages || true)"
  if [ -n "$packages" ]; then
    while IFS= read -r package; do
      [ -n "$package" ] || continue
      package_args+=(-p "$package")
    done <<<"$packages"
    run_checked "lint ciblé Rust : $packages" cargo clippy "${package_args[@]}" --all-targets -- -D warnings
    run_checked "tests unitaires ciblés Rust : $packages" cargo test "${package_args[@]}" --lib --no-fail-fast
    local target_package target_name
    while IFS=$'\t' read -r target_package target_name; do
      [ -n "$target_package" ] || continue
      run_checked "test d'intégration ciblé : $target_package/$target_name" \
        cargo test -p "$target_package" --test "$target_name" --no-fail-fast
    done < <(changed_test_targets)
  else
    echo "Contrôles Rust ciblés : aucun crate modifié"
  fi
  run_conditional_guards
  if has_changed '^(client/|tools/system_map/)'; then
    run_godot_suites
  fi
  if has_changed '^(tests/tools/|tools/.*\.py$)'; then
    run_checked "tests outils Python" python3 -m unittest discover -s tests/tools
  fi
  if has_changed '^(observatory/|tests/observatory_test.py$)'; then
    run_checked "tests observatoire Python" env PYTHONPATH=. python3 tests/observatory_test.py
  fi
  if has_changed '^(docs/|specs/|regles/|schemas/)'; then
    run_checked "contrôle documentaire" python3 tools/check_docs.py
  fi
  if has_changed '^(specs/noyau/mcd/|specs/noyau/mld/)'; then
    run_checked "contrôle MLD" python3 tools/build_mld.py --check
  fi
  if has_changed '^(schemas/tables/|specs/noyau/mld/)'; then
    run_checked "contrôle schémas de tables" python3 tools/build_table_schemas.py --check
  fi
  if has_changed '^(schemas/sql/|schemas/tables/|specs/noyau/mld/)'; then
    run_checked "contrôle SQL du monde" python3 tools/build_world_sql.py --check
  fi
  if has_changed '^(schemas/protocol/|schemas/views/|specs/noyau/protocole)'; then
    run_checked "contrôle exemples de protocole" python3 tools/check_protocol_examples.py
  fi
  print_duration_summary
  [ "${#failures[@]}" -eq 0 ]
}

run_wip() {
  # @wip scenarios measure progress and never block (V4). The M12 scenarios need PostgreSQL: their
  # exclusion is displayed, never silent (reply Q-P3 of 2026-11-24).
  timed_capture "Rust : acceptation @wip" cargo test --workspace --no-fail-fast --test acceptance -- --tags '@wip'
  printf '%s\n' "$CAPTURED_OUTPUT" | tail -n 40
  printf '%s\n' "$CAPTURED_OUTPUT" | bash tools/ligne_m12.sh || fail "ECHEC ligne M12 : crates/g1_storage"
  print_duration_summary
  [ "${#failures[@]}" -eq 0 ]
}

if [ "$mode" = "quick" ]; then
  run_quick
  exit $?
elif [ "$mode" = "intermediate" ]; then
  run_intermediate
  exit $?
elif [ "$mode" = "wip" ]; then
  run_wip
  exit $?
fi

# 0. Guard of the provisional toy world: marks present, no reference from outside.
guard tools/garde_monde_jouet.sh

# 0a. No change set touches both the bench and the kernel or toy-world (BG-T01a..d, BG-I1).
guard tools/garde_banc.sh

# 0d. Storage bench: marks, no reference from outside, nothing launching a measure, no secret (BS-T01 to BS-T04).
guard tools/garde_stockage.sh

# 0c. The Rust workflow runs format, lints and tests in debug and in release (GD-T08, GD-I4).
guard tools/garde_ci_rust.sh

# 0e. Repository tooling: exact toolchain, tracked lock file (SD-T07).
guard tools/garde_outillage.sh

# 0f. Kernel lints refuse floats and unsafe (SD-T01, SD-T06).
guard tools/garde_lints.sh

# 0g. No file of the index cites a file that exists but is not tracked (plan of 2026-12-03, step 6).
run_checked "garde : fichiers suivis" python3 tools/garde_fichiers_suivis.py

# 0b. The kernel does not depend on the G1 bench (BG-T02, SD-I10).
if cargo tree -p kernel 2>&1 | grep -q g1_bench; then
  fail "ECHEC BG-T02 : le noyau dépend de g1_bench"
else
  echo "Dépendances : le noyau ne dépend pas de g1_bench (BG-T02) OK"
fi

# 1. Rust: one pass over the whole workspace for each step, so that every crate shares one build
#    (one set of features, the kernel compiled once); then every test category, counted and
#    displayed per crate:
#    - format and lints: blocking, before any test;
#    - unit tests (--lib): must pass;
#    - integration tests (every tests/*.rs except the Cucumber harness): must pass;
#    - duration guarantees (tests/duration.rs): in release, ten-year tests included (GD-T01 to GD-T07);
#    - acceptance suite without @wip (the harness default when no --tags is given): must pass
#      (undefined steps fail, see the harness);
#    - acceptance suite @wip: not run here, see the `wip` mode (V4).
#    --no-fail-fast: one failing crate never hides the others.
#    A crate with no unit test, no integration test and no scenario outside @wip fails
#    (0 crate is accepted for now). @wip scenarios never satisfy this rule.
#    Doc-tests are not run by this script.
# Per crate of a cargo test output: "crate unit integration ignored scenarios", the crate read from
# the path of each "Running" line. Only the suites that passed count.
count_by_crate() {
  awk '
    /^ *Running / {
      if (match($0, /target\/[a-z]+\/build\/[^\/]+/)) { n = split(substr($0, RSTART, RLENGTH), a, "/"); c = a[n] }
      unit = ($2 == "unittests"); seen[c] = 1
    }
    /^test result: ok\./ {
      p = 0; i = 0
      if (match($0, /[0-9]+ passed/)) p = substr($0, RSTART, RLENGTH) + 0
      if (match($0, /[0-9]+ ignored/)) i = substr($0, RSTART, RLENGTH) + 0
      if (unit) U[c] += p; else T[c] += p
      I[c] += i
    }
    /^[0-9]+ scenarios? \(/ { if (!(c in S)) { S[c] = $1 + 0; L[c] = $0 } }
    END { for (c in seen) printf "%s %d %d %d %d %s\n", c, U[c], T[c], I[c], S[c], L[c] }'
}
packages=""
for manifest in $(find crates -maxdepth 2 -name Cargo.toml | sort); do
  grep -q '^\[package\]' "$manifest" && packages="$packages $(basename "$(dirname "$manifest")")"
done
if [ -z "$packages" ]; then
  echo "Rust : 0 crate, 0 test"
else
  timed_capture "Rust : formatage" cargo fmt --all --check
  out="$CAPTURED_OUTPUT"
  if [ "$CAPTURED_STATUS" -eq 0 ]; then
    echo "Rust : cargo fmt --all --check OK"
  else
    echo "$out"; fail "ECHEC Rust (cargo fmt --check)"
  fi
  timed_capture "Rust : clippy" cargo clippy --workspace --all-targets -- -D warnings
  out="$CAPTURED_OUTPUT"
  if [ "$CAPTURED_STATUS" -eq 0 ]; then
    echo "Rust : cargo clippy --workspace --all-targets -D warnings OK"
  else
    echo "$out"; fail "ECHEC Rust (cargo clippy -D warnings)"
  fi
  # Integration targets: every tests/*.rs of every crate except the Cucumber harness (acceptance)
  # and the duration guarantees (run in release below).
  targets=$(for f in crates/*/tests/*.rs; do basename "$f" .rs; done | grep -vxE 'acceptance|duration' | sort -u | sed 's/^/--test /' | tr '\n' ' ')
  timed_capture "Rust : compilation du banc G1" cargo test -p g1_storage --test acceptance --no-run
  if [ "$CAPTURED_STATUS" -ne 0 ]; then
    echo "$CAPTURED_OUTPUT"; fail "ECHEC Rust (compilation du banc G1)"
  fi
  # shellcheck disable=SC2086
  timed_capture "Rust : tests debug" cargo test --workspace --no-fail-fast --lib $targets
  tests_out="$CAPTURED_OUTPUT"
  if [ "$CAPTURED_STATUS" -ne 0 ]; then
    echo "$tests_out"; fail "ECHEC Rust (tests unitaires ou d'intégration)"
  fi
  timed_capture "Rust : garanties de durée release" cargo test --release --workspace --no-fail-fast --test duration -- --include-ignored
  long_out="$CAPTURED_OUTPUT"
  if [ "$CAPTURED_STATUS" -ne 0 ]; then
    echo "$long_out"; fail "ECHEC Rust (garanties de durée, release)"
  fi
  echo "Rust : tests de durée en release, 10 ans inclus (GD-T01 à GD-T07)"
  timed_capture "Rust : acceptation hors @wip" cargo test --workspace --no-fail-fast --test acceptance
  gate_out="$CAPTURED_OUTPUT"
  if [ "$CAPTURED_STATUS" -ne 0 ]; then
    echo "$gate_out"; fail "ECHEC Rust (acceptation hors @wip)"
  fi
  counts=$(printf '%s\n%s\n' "$tests_out" "$long_out" | count_by_crate)
  gates=$(printf '%s\n' "$gate_out" | count_by_crate)
  for crate in $packages; do
    read -r _ units integ ignored _ _ <<<"$(grep "^$crate " <<<"$counts" || echo "$crate 0 0 0 0")"
    read -r _ _ _ _ scenarios _ <<<"$(grep "^$crate " <<<"$gates" || echo "$crate 0 0 0 0")"
    echo "Rust : crates/$crate, $units test(s) unitaire(s), $integ test(s) d'intégration ($ignored ignoré(s)), $scenarios scénario(s) hors @wip"
    [ $(( units + integ + scenarios )) -gt 0 ] || fail "ECHEC Rust : crates/$crate n'a ni test unitaire, ni test d'intégration, ni scénario hors @wip"
  done
fi

# 2. Python: 0 test is accepted; any failure or error is not.
timed_capture "Python : tests outils" python3 -m unittest discover -s tests/tools
out="$CAPTURED_OUTPUT"
code="$CAPTURED_STATUS"
n=$(echo "$out" | sed -n 's/^Ran \([0-9]*\) test.*/\1/p')
echo "Python : ${n:-0} test(s)"
if [ "$code" -ne 0 ] && [ "${n:-}" != "0" ]; then echo "$out"; fail "ECHEC Python"; fi

# 2a. Godot suites (system map, client): defined above, see run_godot_suites.
run_godot_suites

# 3. Documentation.
timed_capture "Documentation : check_docs" python3 tools/check_docs.py
docs_output="$CAPTURED_OUTPUT"
docs_status="$CAPTURED_STATUS"
printf '%s\n' "$docs_output"
if [ "$docs_status" -ne 0 ] || ! printf '%s\n' "$docs_output" | grep -q "0 erreur(s), 0 avertissement(s)\."; then
  fail "ÉCHEC : check_docs.py doit rendre 0 erreur(s), 0 avertissement(s)."
fi
# 3a. Requirements (XX-Tnn of specs/noyau) that no test or scenario cites: information only, never blocks.
timed_capture "Documentation : exigences sans test" python3 tools/exigences_sans_test.py
printf '%s\n' "$CAPTURED_OUTPUT"
[ "$CAPTURED_STATUS" -eq 0 ] || echo "AVERTISSEMENT : exigences_sans_test.py a échoué (information seulement)."
# 3b. Protocol examples must validate against the JSON schemas (schemas/protocol, schemas/views).
timed_capture "Documentation : exemples de protocole" python3 tools/check_protocol_examples.py
printf '%s\n' "$CAPTURED_OUTPUT"
[ "$CAPTURED_STATUS" -eq 0 ] || fail "ECHEC : exemples de protocole non conformes aux schémas."
# 4. MCD views: every specs/noyau/mcd/*.mcd must compile with Mocodo (fails if Mocodo is
#    missing or reports an error). Output goes to a temporary directory.
if ! command -v mocodo >/dev/null 2>&1; then
  fail "ECHEC Mocodo : commande « mocodo » introuvable (pip install --user mocodo)"
else
  mcd_files=$(find specs/noyau/mcd -maxdepth 1 -name '*.mcd' | sort)
  [ -n "$mcd_files" ] || fail "ECHEC Mocodo : aucun fichier specs/noyau/mcd/*.mcd"
  mcd_tmp=$(mktemp -d)
  trap 'rm -rf "$mcd_tmp"' EXIT
  mcd_count=0
  for f in $mcd_files; do
    timed_capture "Mocodo : $(basename "$f")" mocodo --input "$f" --output_dir "$mcd_tmp"
    mocodo_out="$CAPTURED_OUTPUT"
    if [ "$CAPTURED_STATUS" -ne 0 ] \
      || printf '%s\n' "$mocodo_out" | grep -qiE 'error|erreur'; then
      echo "$mocodo_out"; fail "ECHEC Mocodo : $f"
    else
      mcd_count=$((mcd_count + 1))
    fi
  done
  echo "Mocodo : $mcd_count vue(s) compilée(s)"
fi

# 5. Generated MLD: specs/noyau/mld/ must match what tools/build_mld.py produces from the views.
run_checked "MLD : cohérence" python3 tools/build_mld.py --check

# 6. Table schemas: schemas/tables/ must match what tools/build_table_schemas.py produces from the MLD.
run_checked "Schémas de table : cohérence" python3 tools/build_table_schemas.py --check

# 7. World SQL definition: schemas/sql/monde.sql must match the table schemas (WD-T07). No server is needed.
run_checked "SQL du monde : cohérence" python3 tools/build_world_sql.py --check

# Summary: every failure, in the order met.
if [ "${#failures[@]}" -gt 0 ]; then
  echo
  echo "Vérification : ${#failures[@]} échec(s)"
  for f in "${failures[@]}"; do echo "  - $f"; done
  print_duration_summary
  exit 1
fi
print_duration_summary
echo "Vérification complète : OK"
