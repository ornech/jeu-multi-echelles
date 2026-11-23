#!/usr/bin/env bash
# Guard of the G1 bench (specs/noyau/banc-g1.md, BG-I1, BG-T01a..d): the change set about to be
# committed (index and working tree against HEAD, plus untracked files) never touches both the
# bench (crates/g1_bench, tests/g1-bench) and the kernel or the toy world (crates/kernel,
# crates/toy-world). Never masks a failure. Does not scan the history.
set -euo pipefail
cd "$(dirname "$0")/.."

changed=$( { git diff --no-renames --name-only HEAD; git ls-files --others --exclude-standard; } | sort -u)
bench=$(printf '%s\n' "$changed" | grep -E '^(crates/g1_bench|tests/g1-bench)/' || true)
core=$(printf '%s\n' "$changed" | grep -E '^crates/(kernel|toy-world)/' || true)

if [ -n "$bench" ] && [ -n "$core" ]; then
  echo "ECHEC BG-T01 : le même lot modifie le banc et le noyau ou le monde jouet (commiter séparément) :"
  printf '  banc : %s\n' $bench
  printf '  noyau ou monde jouet : %s\n' $core
  exit 1
fi
echo "Garde banc : aucun lot ne modifie à la fois le banc et le noyau ou le monde jouet (BG-T01) OK"
