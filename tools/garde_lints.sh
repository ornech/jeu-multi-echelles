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
  # Kernel route tests embed this shared time reference from the workspace root.
  mkdir -p "$tmp/ws/data/monde-reference/parametres"
  cp "$root/data/monde-reference/parametres/temps.json" "$tmp/ws/data/monde-reference/parametres/temps.json"
  # The loaders are only dev-dependencies of the kernel and are not copied.
  sed -i '/^rule_loader = /d;/^starting_world = /d' "$tmp/ws/crates/kernel/Cargo.toml"
  cp "$root/rust-toolchain.toml" "$root/rustfmt.toml" "$root/Cargo.lock" "$tmp/ws/"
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

# SD-T12: a badly formatted file fails `cargo fmt --all --check`; the healthy copy passes it.
fresh_copy
fmt_check() {
  (cd "$tmp/ws" && cargo fmt --all --check >"$tmp/out" 2>&1)
}
if ! fmt_check; then
  echo "ECHEC SD-T12 : la copie saine du noyau échoue à cargo fmt --check"; cat "$tmp/out"; exit 1
fi
cp "$root/tests/negative/badly_formatted.rs" "$tmp/ws/crates/kernel/src/badly_formatted.rs"
printf 'pub mod badly_formatted;\n' >> "$tmp/ws/crates/kernel/src/lib.rs"
if fmt_check; then
  echo "ECHEC SD-T12 : un fichier mal formaté passe cargo fmt --check"; exit 1
fi

# SD-T03: an overflow at run time fails the release tests. Only the faulty test is run (filter
# "overflows") and the heavy dev-dependencies are cut from the copy; serde_json stays so that the
# unit tests of the kernel compile.
fresh_copy
sed -i "/^\[dev-dependencies\]/,\$d" "$tmp/ws/crates/kernel/Cargo.toml"
printf '[dev-dependencies]\nserde_json = "1.0.154"\n\n[lints]\nworkspace = true\n' >> "$tmp/ws/crates/kernel/Cargo.toml"
release_tests() {
  (cd "$tmp/ws" && CARGO_TARGET_DIR="$tmp/target" cargo test -p kernel --lib --release --offline -- overflows >"$tmp/out" 2>&1)
}
if ! release_tests; then
  echo "ECHEC SD-T03 : la copie saine du noyau échoue aux tests en release"; cat "$tmp/out"; exit 1
fi
cp "$root/tests/negative/overflow_runtime.rs" "$tmp/ws/crates/kernel/src/overflow_runtime.rs"
printf '#[cfg(test)]\nmod overflow_runtime;\n' >> "$tmp/ws/crates/kernel/src/lib.rs"
if release_tests; then
  echo "ECHEC SD-T03 : le débordement à l'exécution ne fait pas échouer cargo test --release"; exit 1
fi
if ! grep -q "overflow" "$tmp/out"; then
  echo "ECHEC SD-T03 : l'échec n'est pas un débordement"; cat "$tmp/out"; exit 1
fi
echo "Garde lints : flottants, unsafe dans le noyau et débordement refusés et format refusés (SD-T01, SD-T03, SD-T06, SD-T12) OK"
