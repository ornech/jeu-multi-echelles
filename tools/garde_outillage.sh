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
echo "Garde outillage : chaîne d'outils exacte, Cargo.lock suivi (SD-T07) OK"
