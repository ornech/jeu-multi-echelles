#!/usr/bin/env bash
# Guard of the provisional toy world (specs/noyau/monde-jouet.md, section 8).
# Fails if a toy-world file lacks the PROVISIONAL(toy-world) mark, or if
# anything outside the toy world refers to it, except the G1 bench
# (specs/noyau/banc-g1.md) and the G1 storage bench (specs/noyau/banc-g1-stockage.md), which measure the
# toy world. Never masks a failure.
set -euo pipefail
cd "$(dirname "$0")/.."
MARK='PROVISIONAL(toy-world)'
fail=0

# 1. Every toy-world file carries the mark in its first lines.
files=$(find crates/toy-world schemas/toy tests/toy-world -type f -not -path '*/target/*' | sort)
files="$files
specs/noyau/monde-jouet.md"
while IFS= read -r f; do
  [ -n "$f" ] || continue
  if ! head -n 5 "$f" | grep -q "$MARK"; then
    echo "ECHEC garde monde jouet : $f n'a pas la marque $MARK dans ses 5 premières lignes"
    fail=1
  fi
done <<< "$files"

# 2. The kernel and the other crates never refer to the toy world.
others=$(find crates -mindepth 1 -maxdepth 1 -type d -not -name toy-world -not -name g1_bench -not -name g1_storage | sort)
for d in $others; do
  if grep -rIlE 'toy[-_]world' "$d" --exclude-dir=target >/dev/null 2>&1; then
    echo "ECHEC garde monde jouet : $d fait référence au monde jouet :"
    grep -rInE 'toy[-_]world' "$d" --exclude-dir=target | head -5
    fail=1
  fi
done

[ "$fail" -eq 0 ] || exit 1
count=$(printf '%s\n' "$files" | grep -c .)
echo "Garde monde jouet : $count fichier(s) marqués, aucune référence hors du monde jouet"
