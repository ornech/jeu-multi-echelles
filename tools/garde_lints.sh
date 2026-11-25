#!/usr/bin/env bash
# Guard of the kernel lints (specs/noyau/outillage-du-depot.md, SD-T01, SD-T06): a copy of the kernel
# in a throwaway workspace accepts clippy, and refuses each faulty file of tests/negative/.
# Argument: repository root (default: this repository).
set -euo pipefail
root="$(cd "${1:-$(dirname "$0")/..}" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fresh_copy() {
  rm -rf "$tmp/ws"
  mkdir -p "$tmp/ws/crates"
  cp -r "$root/crates/kernel" "$tmp/ws/crates/kernel"
  cp "$root/rust-toolchain.toml" "$root/Cargo.lock" "$tmp/ws/"
  # Same workspace lints as the repository, kernel only.
  sed 's#^members = .*#members = ["crates/kernel"]#' "$root/Cargo.toml" > "$tmp/ws/Cargo.toml"
}

lint() {
  (cd "$tmp/ws" && CARGO_TARGET_DIR="$tmp/target" cargo clippy -p kernel --lib --offline -- -D warnings >"$tmp/out" 2>&1)
}

fresh_copy
if ! lint; then
  echo "ECHEC SD-T01 : la copie saine du noyau échoue à clippy"; cat "$tmp/out"; exit 1
fi

for faulty in float_arithmetic unsafe_block unsafe_allow; do
  fresh_copy
  cp "$root/tests/negative/$faulty.rs" "$tmp/ws/crates/kernel/src/$faulty.rs"
  printf 'pub mod %s;\n' "$faulty" >> "$tmp/ws/crates/kernel/src/lib.rs"
  if lint; then
    echo "ECHEC : le fichier fautif $faulty.rs passe clippy"; exit 1
  fi
done
echo "Garde lints : flottants et unsafe refusés dans le noyau (SD-T01, SD-T06) OK"
