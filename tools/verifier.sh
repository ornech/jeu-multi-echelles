#!/usr/bin/env bash
# Single pre-commit command: Rust tests, Python tests, system map and client tests, documentation
# check.
# Never masks a failure. Prints the number of tests of each suite.
# Runs every check even after a failure, then lists all the failures and exits 1 if there was
# any (plan of 2026-12-03, docs/feuille-de-route.md, step 6): one failure never hides the others.
# Run from anywhere: bash tools/verifier.sh
set -uo pipefail
cd "$(dirname "$0")/.."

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
guard() { bash "$@" || fail "ECHEC garde : $*"; }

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
python3 tools/garde_fichiers_suivis.py || fail "ECHEC garde : fichiers cités non suivis (git add)"

# 0b. The kernel does not depend on the G1 bench (BG-T02, SD-I10).
if cargo tree -p kernel 2>&1 | grep -q g1_bench; then
  fail "ECHEC BG-T02 : le noyau dépend de g1_bench"
else
  echo "Dépendances : le noyau ne dépend pas de g1_bench (BG-T02) OK"
fi

# 1. Rust: per crate, format, lints, then every test category, each counted and displayed:
#    - unit tests (--lib): must pass;
#    - integration tests (every tests/*.rs except the Cucumber harness): must pass;
#    - acceptance suite without @wip (the harness default when no --tags is given): must pass
#      (undefined steps fail, see the harness);
#    - acceptance suite @wip: measures progress, never blocks.
#    A crate with no unit test, no integration test and no scenario outside @wip fails
#    (0 crate is accepted for now). @wip scenarios, even failing, never satisfy this rule.
#    Doc-tests are not run by this script.
# Sum of the "N passed" (or "N ignored") figures of a cargo test output.
sum_results() { # $1 = output, $2 = passed|ignored
  local n
  n=$(printf '%s\n' "$1" | sed -n "s/^test result: ok\. .*[ ;] *\([0-9]*\) $2.*/\1/p; s/^test result: ok\. \([0-9]*\) $2.*/\1/p" | paste -sd+ - | bc)
  echo "${n:-0}"
}
crates=$(find . -name Cargo.toml -not -path './target/*' -not -path './.git/*' | sort)
if [ -z "$crates" ]; then
  echo "Rust : 0 crate, 0 test"
else
  for manifest in $crates; do
    # A workspace root has no [package]; its members are listed on their own.
    grep -q '^\[package\]' "$manifest" || continue
    dir=$(dirname "$manifest")
    # Format and lints: blocking, before any test.
    if out=$(cargo fmt --manifest-path "$manifest" --check 2>&1); then
      echo "Rust : $manifest, cargo fmt --check OK"
    else
      echo "$out"; fail "ECHEC Rust (cargo fmt --check) : $manifest"
    fi
    if out=$(cargo clippy --manifest-path "$manifest" --all-targets -- -D warnings 2>&1); then
      echo "Rust : $manifest, cargo clippy --all-targets -D warnings OK"
    else
      echo "$out"; fail "ECHEC Rust (cargo clippy -D warnings) : $manifest"
    fi
    # Unit tests. A failed suite counts no test.
    units=0
    if out=$(cargo test --manifest-path "$manifest" --lib 2>&1); then
      units=$(sum_results "$out" passed)
      echo "Rust : $manifest, $units test(s) unitaire(s)"
    else
      echo "$out"; fail "ECHEC Rust (tests unitaires) : $manifest"
    fi
    # Integration tests: every tests/*.rs except the Cucumber harness (acceptance).
    integ=0
    targets=""
    for f in "$dir"/tests/*.rs; do
      [ -e "$f" ] || continue
      name=$(basename "$f" .rs)
      [ "$name" = "acceptance" ] && continue
      # Duration guarantees: run in release below, ten-year tests included (GD-T02, GD-T04).
      [ "$name" = "duration" ] && continue
      targets="$targets --test $name"
    done
    if [ -n "$targets" ]; then
      # shellcheck disable=SC2086
      if out=$(cargo test --manifest-path "$manifest" $targets 2>&1); then
        integ=$(sum_results "$out" passed)
        ignored=$(sum_results "$out" ignored)
        echo "Rust : $manifest, $integ test(s) d'intégration ($ignored ignoré(s))"
      else
        echo "$out"; fail "ECHEC Rust (tests d'intégration) : $manifest"
      fi
    else
      echo "Rust : $manifest, 0 test d'intégration"
    fi
    if [ -e "$dir/tests/duration.rs" ]; then
      start=$SECONDS
      if out=$(cargo test --release --manifest-path "$manifest" --test duration -- --include-ignored 2>&1); then
        long=$(sum_results "$out" passed)
        integ=$(( integ + long ))
        echo "Rust : $manifest, $long test(s) de durée en release, 10 ans inclus, $(( SECONDS - start )) s (GD-T01 à GD-T07)"
      else
        echo "$out"; fail "ECHEC Rust (garanties de durée, release) : $manifest"
      fi
    fi
    scenarios=0
    if grep -q 'name = "acceptance"' "$manifest"; then
      gate=0
      if out=$(cargo test --manifest-path "$manifest" --test acceptance 2>&1); then
        gate=$(echo "$out" | sed -n 's/^\([0-9]*\) scenarios\?.*/\1/p' | head -1)
        echo "Acceptation hors @wip : ${gate:-0} scénario(s), tous réussis"
      else
        echo "$out"; fail "ECHEC Rust (acceptation hors @wip) : $manifest"
      fi
      out=$(cargo test --manifest-path "$manifest" --test acceptance -- --tags '@wip' 2>&1)
      echo "Acceptation @wip (avancement, ne bloque pas) : $(echo "$out" | grep -E '^[0-9]+ scenarios?' | head -1)"
      # The M12 scenarios need PostgreSQL: their exclusion is displayed, never silent (reply Q-P3 of 2026-11-24).
      if [ "$(basename "$dir")" = "g1_storage" ]; then
        echo "$out" | bash tools/ligne_m12.sh || fail "ECHEC ligne M12 : $manifest"
      fi
      scenarios=${gate:-0}
    fi
    [ $(( units + integ + scenarios )) -gt 0 ] || fail "ECHEC Rust : $manifest n'a ni test unitaire, ni test d'intégration, ni scénario hors @wip"
  done
fi

# 2. Python: 0 test is accepted; any failure or error is not.
out=$(python3 -m unittest discover -s tests/tools 2>&1)
code=$?
n=$(echo "$out" | sed -n 's/^Ran \([0-9]*\) test.*/\1/p')
echo "Python : ${n:-0} test(s)"
if [ "$code" -ne 0 ] && [ "${n:-}" != "0" ]; then echo "$out"; fail "ECHEC Python"; fi

# 2a. System map (specs/noyau/carte-affichage.md, section 7): Godot 4.7.2 is required, its absence fails.
# The exit status alone is not trusted: the success marker is required and no script error is accepted.
godot_suite() { # $1 = project path, $2 = success marker, $3 = label
  local out
  if out=$(XDG_DATA_HOME="$XDG_CONFIG_HOME" timeout 120 godot --headless --path "$1" --script res://tests/run_tests.gd 2>&1) \
    && grep -q "^$2\$" <<<"$out" && ! grep -qE 'SCRIPT ERROR|Parse Error' <<<"$out"; then
    echo "$3 : Godot $godot_version, tests réussis"
  else
    echo "$out"; fail "ECHEC $3 : tests Godot"
  fi
}
godot_version=""
if ! command -v godot >/dev/null 2>&1; then
  fail "ECHEC carte : commande « godot » introuvable (Godot 4.7.2 attendu)"
else
  godot_version=$(godot --version 2>/dev/null || true)
  case "$godot_version" in
    4.7.2.*)
      godot_suite tools/system_map 'system_map tests: OK' Carte
      # 2b. Client panels (specs/noyau/client-panneaux.md, section 5), same Godot version.
      godot_suite client 'client tests: OK' Client
      ;;
    *) fail "ECHEC carte : Godot 4.7.2 attendu, version trouvée : « $godot_version »" ;;
  esac
fi

# 3. Documentation.
docs_output="$(python3 tools/check_docs.py)"
printf '%s\n' "$docs_output"
if ! printf '%s\n' "$docs_output" | grep -q "0 erreur(s), 0 avertissement(s)\."; then
  fail "ÉCHEC : check_docs.py doit rendre 0 erreur(s), 0 avertissement(s)."
fi
# 3a. Requirements (XX-Tnn of specs/noyau) that no test or scenario cites: information only, never blocks.
python3 tools/exigences_sans_test.py || echo "AVERTISSEMENT : exigences_sans_test.py a échoué (information seulement)."
# 3b. Protocol examples must validate against the JSON schemas (schemas/protocol, schemas/views).
python3 tools/check_protocol_examples.py || fail "ECHEC : exemples de protocole non conformes aux schémas."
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
    if ! mocodo_out=$(mocodo --input "$f" --output_dir "$mcd_tmp" 2>&1) \
      || printf '%s\n' "$mocodo_out" | grep -qiE 'error|erreur'; then
      echo "$mocodo_out"; fail "ECHEC Mocodo : $f"
    else
      mcd_count=$((mcd_count + 1))
    fi
  done
  echo "Mocodo : $mcd_count vue(s) compilée(s)"
fi

# 5. Generated MLD: specs/noyau/mld/ must match what tools/build_mld.py produces from the views.
python3 tools/build_mld.py --check || fail "ECHEC MLD : régénérer avec python3 tools/build_mld.py"

# 6. Table schemas: schemas/tables/ must match what tools/build_table_schemas.py produces from the MLD.
python3 tools/build_table_schemas.py --check || fail "ECHEC schémas de table : régénérer avec python3 tools/build_table_schemas.py"

# 7. World SQL definition: schemas/sql/monde.sql must match the table schemas (WD-T07). No server is needed.
python3 tools/build_world_sql.py --check || fail "ECHEC définition SQL : régénérer avec python3 tools/build_world_sql.py"

# Summary: every failure, in the order met.
if [ "${#failures[@]}" -gt 0 ]; then
  echo
  echo "Vérification : ${#failures[@]} échec(s)"
  for f in "${failures[@]}"; do echo "  - $f"; done
  exit 1
fi
echo "Vérification complète : OK"
