#!/usr/bin/env bash
# Single pre-commit command: Rust tests, Python tests, documentation check.
# Never masks a failure. Prints the number of tests of each suite.
# Run from anywhere: bash tools/verifier.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# 1. Rust: every crate must run at least one test (0 crate is accepted for now).
crates=$(find . -name Cargo.toml -not -path './target/*' -not -path './.git/*' | sort)
if [ -z "$crates" ]; then
  echo "Rust : 0 crate, 0 test"
else
  for manifest in $crates; do
    # A workspace root has no [package]; its members are listed on their own.
    grep -q '^\[package\]' "$manifest" || continue
    out=$(cargo test --manifest-path "$manifest" 2>&1) || { echo "$out"; echo "ECHEC Rust : $manifest"; exit 1; }
    n=$(echo "$out" | sed -n 's/^test result: ok\. \([0-9]*\) passed.*/\1/p' | paste -sd+ - | bc)
    echo "Rust : $manifest, ${n:-0} test(s)"
    [ "${n:-0}" -gt 0 ] || { echo "ECHEC Rust : $manifest n'a aucun test"; exit 1; }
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
echo "Vérification complète : OK"
