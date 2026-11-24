#!/usr/bin/env bash
# Guard of the G1 storage bench (specs/noyau/banc-g1-stockage.md, BS-I3, BS-I4, BS-I5; BS-T01..T04):
# (BS-T01) the PROVISIONAL(g1-storage) mark is in the first 5 lines of the spec, the plan, every file of
# crates/g1_storage and of tests/g1-storage; (BS-T02) nothing outside the bench references g1_storage;
# (BS-T03) verifier.sh launches no psql or measure, exports an empty XDG_CONFIG_HOME, and no test run by it can
# read the bench configuration file (XDG_CONFIG_HOME); the acceptance command is documented in the plan (§8); (BS-T04) no .env file and no
# connection string with a literal password. Never masks a failure. Scans the working tree.
set -uo pipefail
cd "$(dirname "$0")/.."

MARK='PROVISIONAL(g1-storage)'
SPEC=specs/noyau/banc-g1-stockage.md
PLAN=specs/noyau/banc-g1-stockage-plan-de-code.md
VERIFIER=tools/verifier.sh
CRATE=crates/g1_storage
failures=0
fail() { echo "ECHEC $1 : $2"; failures=$((failures + 1)); }

# Tracked and untracked (not ignored) files that exist in the working tree.
files=$( { git ls-files; git ls-files --others --exclude-standard; } | sort -u | while IFS= read -r f; do [ -f "$f" ] && printf '%s\n' "$f"; done)

# BS-T01
for f in "$SPEC" "$PLAN"; do
  if [ ! -f "$f" ]; then fail BS-T01 "fichier absent : $f"; fi
done
marked=$(printf '%s\n' "$files" | grep -E "^($CRATE|tests/g1-storage)/|^($SPEC|$PLAN)\$" || true)
while IFS= read -r f; do
  [ -z "$f" ] && continue
  head -n 5 "$f" | grep -qF "$MARK" || fail BS-T01 "marque $MARK absente des 5 premières lignes : $f"
done <<< "$marked"

# BS-T02
others=$(find crates -mindepth 1 -maxdepth 1 -type d -not -name g1_storage -not -name g1_bench 2>/dev/null | sort)
scope=$(printf '%s\n' "$files" | grep -E "^(schemas|regles)/|^($(printf '%s' "$others" | paste -sd'|'))/" || true)
while IFS= read -r f; do
  [ -z "$f" ] && continue
  if grep -qE 'g1[-_]storage' "$f" 2>/dev/null; then fail BS-T02 "référence à g1-storage depuis : $f"; fi
done <<< "$scope"

# BS-T03
if [ -f "$VERIFIER" ]; then
  code=$(grep -vE '^[[:space:]]*#' "$VERIFIER" || true)
  bad=$(printf '%s\n' "$code" | grep -nE '(^|[^A-Za-z_-])(docker|psql)([^A-Za-z_-]|$)|cargo run|--ignored' || true)
  [ -n "$bad" ] && fail BS-T03 "$VERIFIER lance Docker, psql, une mesure ou des tests ignorés : $bad"
  bad=$(printf '%s\n' "$code" | grep -n -- '--include-ignored' | grep -v duration || true)
  [ -n "$bad" ] && fail BS-T03 "$VERIFIER lance des tests ignorés autres que ceux de durée : $bad"
  printf '%s\n' "$code" | grep -qE '^[[:space:]]*export XDG_CONFIG_HOME([=[:space:]]|$)' \
    || fail BS-T03 "$VERIFIER n'exporte pas XDG_CONFIG_HOME : un test ne doit jamais rencontrer la base"
else
  fail BS-T03 "fichier absent : $VERIFIER"
fi
rust=$(printf '%s\n' "$files" | grep -E "^$CRATE/.*\.rs\$" || true)
while IFS= read -r f; do
  [ -z "$f" ] && continue
  case "$f" in "$CRATE/tests/acceptance.rs")
    # Cucumber harness (harness = false): it counts the excluded M12 scenarios, so it reads the configuration file, but holds no test.
    if grep -qE '#\[(tokio::)?test' "$f"; then fail BS-T03 "le harnais d'acceptation ne contient aucun test : $f"; fi
    continue ;;
  esac
  grep -q 'XDG_CONFIG_HOME' "$f" || continue
  unignored=$(awk '
    /#\[(tokio::)?test/ { t = 1 }
    /#\[ignore/         { i = 1 }
    /(^|[[:space:]])fn[[:space:]]/ { if (t && !i) n++; t = 0; i = 0 }
    END { print n + 0 }' "$f")
  [ "$unignored" -gt 0 ] && fail BS-T03 "un fichier qui lit le fichier de configuration contient un test non ignoré : $f"
done <<< "$rust"
grep -qF "cargo test --release -p g1_storage --test acceptance -- --tags '@wip'" "$PLAN" 2>/dev/null \
  || fail BS-T03 "la commande qui lance les scénarios M12 n'est pas documentée dans $PLAN (§8)"

# BS-T04
envs=$(printf '%s\n' "$files" | grep -E '(^|/)\.env(\..*)?$' || true)
while IFS= read -r f; do
  [ -z "$f" ] && continue
  fail BS-T04 "fichier d'environnement : $f"
done <<< "$envs"
secret='postgres(?:ql)?://[^:/@\s]+:(?!\$|<)[^@\s]+@'
leaks=$(printf '%s\n' "$files" | xargs -d '\n' -r grep -lIP "$secret" 2>/dev/null || true)
while IFS= read -r f; do
  [ -z "$f" ] && continue
  fail BS-T04 "chaîne de connexion avec mot de passe : $f"
done <<< "$leaks"

if [ "$failures" -gt 0 ]; then exit 1; fi
echo "Garde stockage : marques, références, vérificateur et secrets (BS-T01 à BS-T04) OK"
