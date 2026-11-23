#!/usr/bin/env bash
# Guard of the Rust workflow (specs/noyau/garanties-de-duree-g1.md, GD-I4, GD-T08): the continuous
# integration workflow runs format (--check), lints (-D warnings) and tests in debug and in
# release. Commented-out lines do not count. Argument: workflow file (default: the repository's).
set -euo pipefail
cd "$(dirname "$0")/.."

workflow="${1:-.github/workflows/rust.yml}"
if [ ! -f "$workflow" ]; then
  echo "ECHEC GD-T08 : flux de travail Rust absent : $workflow"
  exit 1
fi

active=$(grep -vE '^[[:space:]]*#' "$workflow" || true)
missing=0
need() { # $1 = description, $2 = extended regular expression on an active line
  if ! printf '%s\n' "$active" | grep -Eq "$2"; then
    echo "ECHEC GD-T08 : le flux de travail ne lance pas : $1"
    missing=1
  fi
}
need "cargo fmt avec --check" 'cargo fmt .*--check'
need "cargo clippy avec -D warnings" 'cargo clippy .*-D warnings'
need "cargo test en release" 'cargo test .*--release'
# A debug test line is a cargo test line without --release.
if ! printf '%s\n' "$active" | grep -E 'cargo test' | grep -qv -- '--release'; then
  echo "ECHEC GD-T08 : aucune ligne cargo test sans --release (debug)"
  missing=1
fi
[ "$missing" -eq 0 ] || exit 1
echo "Garde CI Rust : format, lints, tests en debug et en release présents (GD-T08) OK"
