"""Génère la définition des tables PostgreSQL du monde (`schemas/sql/monde.sql`).

Source unique : les schémas de table de `schemas/tables/`, eux-mêmes engendrés du MLD. Règles :
`specs/noyau/stockage-du-monde-postgresql.md`, section 3.1. `--check` échoue si le fichier n'est pas à jour ;
sans option, le script le réécrit.
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCHEMAS_DIR = ROOT / "schemas" / "tables"
OUT = ROOT / "schemas" / "sql" / "monde.sql"
SCHEMA = "monde"

HEADER = "-- Engendré par tools/build_world_sql.py depuis schemas/tables/, ne pas modifier.\n"

# Tables hors MLD : paramètres du monde (texte conservé) et empreintes des fichiers importés.
EXTRA_TABLES = f"""
create table {SCHEMA}."parametre" (
  "nom" text primary key,
  "contenu" json not null
);

create table {SCHEMA}."import" (
  "fichier" text primary key,
  "empreinte" text not null
);
"""


class SqlError(Exception):
    """Un schéma de table ne permet pas de construire sa table."""


def quoted(names):
    return ", ".join(f'"{n}"' for n in names)


def column_sql(table, name, schema, mandatory):
    if "anyOf" in schema:
        typed = [s for s in schema["anyOf"] if s.get("type") != "null"]
        if len(typed) != 1:
            raise SqlError(f"{table}.{name} : type non pris en charge")
        schema = typed[0]
    kind = schema.get("type")
    if kind == "integer":
        sql, check = "bigint", f'"{name}" >= 0'
    elif kind == "string":
        sql, check = "text", f'length("{name}") > 0'
    else:
        raise SqlError(f"{table}.{name} : type non pris en charge")
    not_null = " not null" if mandatory else ""
    return f'  "{name}" {sql}{not_null} check ({check})'


def table_sql(table, schema):
    lines = ['  "rang" bigint not null check ("rang" >= 0)']
    required = set(schema.get("required", []))
    lines += [column_sql(table, name, s, name in required) for name, s in schema["properties"].items()]
    if not schema.get("x-primary-key"):
        raise SqlError(f"{table} : clé primaire absente")
    lines.append(f"  primary key ({quoted(schema['x-primary-key'])})")
    lines += [f"  unique ({quoted(columns)})" for columns in schema.get("x-unique", [])]
    return f'create table {SCHEMA}."{table}" (\n' + ",\n".join(lines) + "\n);\n"


def foreign_keys_sql(table, schema, schemas):
    statements = []
    for column, target in schema.get("x-references", {}).items():
        if target not in schemas:
            raise SqlError(f"{table}.{column} : table visée inconnue « {target} »")
        key = schemas[target].get("x-primary-key", [])
        if len(key) != 1:
            raise SqlError(f"{table}.{column} : la table visée « {target} » n'a pas une clé primaire simple")
        statements.append(
            f'alter table {SCHEMA}."{table}" add foreign key ("{column}")\n'
            f'  references {SCHEMA}."{target}" ("{key[0]}") deferrable initially deferred;\n'
        )
    return statements


def generate(schemas):
    """Texte SQL pour {nom de table: schéma}."""
    parts = [HEADER, f"create schema {SCHEMA};\n"]
    parts += [table_sql(name, schemas[name]) for name in sorted(schemas)]
    parts.append(EXTRA_TABLES.lstrip("\n"))
    for name in sorted(schemas):
        parts += foreign_keys_sql(name, schemas[name], schemas)
    return "\n".join(parts)


def read_schemas(directory=SCHEMAS_DIR):
    return {
        p.name.removesuffix(".schema.json"): json.loads(p.read_text(encoding="utf-8"))
        for p in sorted(directory.glob("*.schema.json"))
    }


def is_stale(expected, path=OUT):
    return not path.exists() or path.read_text(encoding="utf-8") != expected


def main(argv):
    try:
        expected = generate(read_schemas())
    except SqlError as error:
        print(f"ERREUR : {error}")
        return 1
    if "--check" in argv:
        if is_stale(expected):
            print(f"Définition SQL périmée : {OUT.relative_to(ROOT)}")
            return 1
        print("Définition SQL du monde : à jour")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(expected, encoding="utf-8")
    print(f"Définition SQL du monde : écrite dans {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
