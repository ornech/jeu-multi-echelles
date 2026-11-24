#!/usr/bin/env bash
# Makes the exclusion of the M12 scenarios visible (reply Q-P3 of 2026-11-24): reads the output of the
# acceptance harness on stdin and prints its line "M12 non lancés : <N> scénario(s) (exige PostgreSQL ; ...)".
# Fails when the line is absent or counts 0 scenario: an exclusion is never silent, a 0 hides it. Never masks a failure.
set -uo pipefail
line=$(grep -E '^M12 non lancés : [1-9][0-9]* scénario\(s\) \(exige PostgreSQL ; fichier de configuration absent\)$' | head -1 || true)
if [ -z "$line" ]; then
  echo "ECHEC M12 : la ligne « M12 non lancés : <N> scénario(s) (exige PostgreSQL ; fichier de configuration absent) » est absente de la sortie d'acceptation"
  exit 1
fi
printf '%s\n' "$line"
