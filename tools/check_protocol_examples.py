#!/usr/bin/env python3
"""Validate tests/protocol_examples/examples.json against schemas/protocol and schemas/views."""
import json, sys
from pathlib import Path
from jsonschema import Draft202012Validator

root = Path(__file__).resolve().parent.parent
bad = 0
for name, example in json.load(open(root / "tests/protocol_examples/examples.json")):
    path = root / ("schemas/views/" + name[6:] if name.startswith("views/") else f"schemas/protocol/{name}") 
    if not name.startswith("views/"):
        path = Path(str(path) + ".schema.json")
    else:
        path = root / "schemas/views" / (name[6:] + ".schema.json")
    errors = list(Draft202012Validator(json.load(open(path))).iter_errors(example))
    for e in errors:
        bad += 1
        print(f"{name}: {e.message}")
print(f"{bad} erreur(s) d'exemple de protocole")
sys.exit(1 if bad else 0)
