#!/usr/bin/env bash
# Single pre-commit command: Rust tests, Python tests, documentation check.
# Never masks a failure. Prints the number of tests of each suite.
# Run from anywhere: bash tools/verifier.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# Load cargo if installed under $HOME (non-interactive shells do not).
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
# Mocodo is installed under ~/.local/bin (pip --user).
[ -d "$HOME/.local/bin" ] && PATH="$HOME/.local/bin:$PATH"

# 1. Rust: per crate, unit tests (--lib) then the acceptance suite (Cucumber).
#    - unit tests: must pass.
#    - acceptance suite without @wip (the harness default when no --tags is given): must pass
#      (undefined steps fail, see the harness).
#    - acceptance suite @wip: measures progress, never blocks.
#    A crate with no unit test and no scenario outside @wip fails (0 crate is accepted for now).
#    @wip scenarios, even failing, never satisfy this rule.
crates=$(find . -name Cargo.toml -not -path './target/*' -not -path './.git/*' | sort)
if [ -z "$crates" ]; then
  echo "Rust : 0 crate, 0 test"
else
  for manifest in $crates; do
    # A workspace root has no [package]; its members are listed on their own.
    grep -q '^\[package\]' "$manifest" || continue
    # Format and lints: blocking, before any test.
    out=$(cargo fmt --manifest-path "$manifest" --check 2>&1) || { echo "$out"; echo "ECHEC Rust (cargo fmt --check) : $manifest"; exit 1; }
    echo "Rust : $manifest, cargo fmt --check OK"
    out=$(cargo clippy --manifest-path "$manifest" --all-targets -- -D warnings 2>&1) || { echo "$out"; echo "ECHEC Rust (cargo clippy -D warnings) : $manifest"; exit 1; }
    echo "Rust : $manifest, cargo clippy --all-targets -D warnings OK"
    out=$(cargo test --manifest-path "$manifest" --lib 2>&1) || { echo "$out"; echo "ECHEC Rust (tests unitaires) : $manifest"; exit 1; }
    units=$(echo "$out" | sed -n 's/^test result: ok\. \([0-9]*\) passed.*/\1/p' | paste -sd+ - | bc)
    units=${units:-0}
    echo "Rust : $manifest, $units test(s) unitaire(s)"
    scenarios=0
    if grep -q 'name = "acceptance"' "$manifest"; then
      out=$(cargo test --manifest-path "$manifest" --test acceptance 2>&1) || { echo "$out"; echo "ECHEC Rust (acceptation hors @wip) : $manifest"; exit 1; }
      gate=$(echo "$out" | sed -n 's/^\([0-9]*\) scenarios\?.*/\1/p' | head -1)
      echo "Acceptation hors @wip : ${gate:-0} scénario(s), tous réussis"
      set +e
      out=$(cargo test --manifest-path "$manifest" --test acceptance -- --tags '@wip' 2>&1)
      set -e
      wip=$(echo "$out" | sed -n 's/^\([0-9]*\) scenarios\?.*/\1/p' | head -1)
      echo "Acceptation @wip (avancement, ne bloque pas) : $(echo "$out" | grep -E '^[0-9]+ scenarios?' | head -1)"
      scenarios=${gate:-0}
    fi
    [ $(( units + scenarios )) -gt 0 ] || { echo "ECHEC Rust : $manifest n'a ni test unitaire ni scénario hors @wip"; exit 1; }
  done
fi

# 2. Python: 0 test is accepted; any failure or error is not.
set +e
out=$(python3 -m unittest discover -s tests/tools 2>&1)
code=$?
set -e
n=$(echo "$out" | sed -n 's/^Ran \([0-9]*\) test.*/\1/p')
echo "Python : ${n:-0} test(s)"
if [ "$code" -ne 0 ] && [ "${n:-}" != "0" ]; then echo "$out"; echo "ECHEC Python"; exit 1; fi

# 3. Documentation.
docs_output="$(python3 tools/check_docs.py)"
printf '%s\n' "$docs_output"
if ! printf '%s\n' "$docs_output" | grep -q "0 erreur(s), 0 avertissement(s)\."; then
  echo "ÉCHEC : check_docs.py doit rendre 0 erreur(s), 0 avertissement(s)." >&2
  exit 1
fi
# 4. MCD views: every specs/noyau/mcd/*.mcd must compile with Mocodo (fails if Mocodo is
#    missing or reports an error). Output goes to a temporary directory.
command -v mocodo >/dev/null 2>&1 || { echo "ECHEC Mocodo : commande « mocodo » introuvable (pip install --user mocodo)"; exit 1; }
mcd_files=$(find specs/noyau/mcd -maxdepth 1 -name '*.mcd' | sort)
[ -n "$mcd_files" ] || { echo "ECHEC Mocodo : aucun fichier specs/noyau/mcd/*.mcd"; exit 1; }
mcd_tmp=$(mktemp -d)
trap 'rm -rf "$mcd_tmp"' EXIT
mcd_count=0
for f in $mcd_files; do
  mocodo_out=$(mocodo --input "$f" --output_dir "$mcd_tmp" 2>&1) || { echo "$mocodo_out"; echo "ECHEC Mocodo : $f"; exit 1; }
  if printf '%s\n' "$mocodo_out" | grep -qiE 'error|erreur'; then echo "$mocodo_out"; echo "ECHEC Mocodo : $f"; exit 1; fi
  mcd_count=$((mcd_count + 1))
done
echo "Mocodo : $mcd_count vue(s) compilée(s)"

# 5. Generated MLD: specs/noyau/mld/ must match what tools/build_mld.py produces from the views.
python3 tools/build_mld.py --check || { echo "ECHEC MLD : régénérer avec python3 tools/build_mld.py"; exit 1; }

# 6. Table schemas: schemas/tables/ must match what tools/build_table_schemas.py produces from the MLD.
python3 tools/build_table_schemas.py --check || { echo "ECHEC schémas de table : régénérer avec python3 tools/build_table_schemas.py"; exit 1; }

echo "Vérification complète : OK"
