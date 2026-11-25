#!/usr/bin/env bash
# Guard of the repository tooling (specs/noyau/outillage-du-depot.md, SD-T07): the toolchain is
# pinned to an exact version and the lock file is tracked by git.
# Argument: repository root (default: this repository).
set -euo pipefail
root="${1:-$(dirname "$0")/..}"
cd "$root"

if [ ! -f rust-toolchain.toml ]; then
  echo "ECHEC SD-T07 : rust-toolchain.toml absent"
  exit 1
fi
if ! grep -Eq '^channel[[:space:]]*=[[:space:]]*"[0-9]+\.[0-9]+\.[0-9]+"' rust-toolchain.toml; then
  echo "ECHEC SD-T07 : rust-toolchain.toml ne fixe pas une version exacte (x.y.z)"
  exit 1
fi
if ! git ls-files --error-unmatch Cargo.lock >/dev/null 2>&1; then
  echo "ECHEC SD-T07 : Cargo.lock n'est pas suivi par git"
  exit 1
fi

# SD-T12: every crate inherits the workspace lints; g1_bench alone is a documented exception
# and keeps denying float arithmetic.
# SD-T04: overflow checks are explicit in every profile.
for profile in dev release test bench; do
  if ! awk -v p="[profile.$profile]" '$0==p{f=1;next} /^\[/{f=0} f&&/^overflow-checks = true$/{ok=1} END{exit !ok}' Cargo.toml; then
    echo "ECHEC SD-T04 : [profile.$profile] ne fixe pas overflow-checks = true"
    exit 1
  fi
done

shopt -s nullglob
for manifest in crates/*/Cargo.toml; do
  crate="$(basename "$(dirname "$manifest")")"
  if [ "$crate" = "g1_bench" ]; then
    if ! grep -q '^float_arithmetic = "deny"' "$manifest"; then
      echo "ECHEC SD-T12 : g1_bench doit refuser float_arithmetic"
      exit 1
    fi
  elif ! grep -Pzq '\[lints\]\s*\nworkspace = true' "$manifest"; then
    echo "ECHEC SD-T12 : $manifest n'hérite pas des lints du workspace"
    exit 1
  fi
done
echo "Garde outillage : chaîne d'outils exacte, Cargo.lock suivi (SD-T07), lints hérités (SD-T12), débordements contrôlés (SD-T04) OK"
