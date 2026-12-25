"""Génère la définition des tables PostgreSQL du monde (`schemas/sql/monde.sql`).

Source unique : les schémas de table de `schemas/tables/`, eux-mêmes engendrés du MLD. Règles :
`specs/noyau/stockage-du-monde-postgresql.md`, section 3.1, et `specs/noyau/controles-des-donnees-du-monde.md`,
section 3.1. `--check` échoue si le fichier n'est pas à jour ; sans option, le script le réécrit.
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
  "nom" text primary key check (length("nom") > 0),
  "contenu" json not null
);

create table {SCHEMA}."import" (
  "fichier" text primary key check (length("fichier") > 0),
  "empreinte" text not null check ("empreinte" ~ '^[0-9a-f]{{64}}$')
);
"""


class SqlError(Exception):
    """Un schéma de table ne permet pas de construire sa table."""


def quoted(names):
    return ", ".join(f'"{n}"' for n in names)


def literal(value):
    if isinstance(value, int):
        return str(value)
    return "'" + value.replace("'", "''") + "'"


def literals(values):
    return ", ".join(literal(v) for v in values)


def constraint_sql(table, constraint):
    """Contrainte de table d'une entrée de `x-constraints` ; None quand la colonne la porte (`not null`)."""
    kind = constraint["kind"]
    if kind == "required":
        return None
    if kind == "unique":
        return f"  unique ({quoted(constraint['columns'])})"
    if kind == "exactly_one":
        expression = f"num_nonnulls({quoted(constraint['columns'])}) = 1"
    elif kind == "at_most_one":
        expression = f"num_nonnulls({quoted(constraint['columns'])}) <= 1"
    elif kind == "all_or_none":
        expression = f"num_nonnulls({quoted(constraint['columns'])}) in (0, {len(constraint['columns'])})"
    elif kind == "sourced":
        expression = f'"statut" in ({literals(constraint["values"])})'
    else:
        column = f'"{constraint["column"]}"'
        if kind == "greater_than":
            expression = f"{column} > {literal(constraint['value'])}"
        elif kind == "less_than":
            expression = f"{column} < {literal(constraint['value'])}"
        elif kind == "at_most":
            expression = f"{column} <= {literal(constraint['value'])}"
        elif kind == "not_above":
            expression = f'{column} <= "{constraint["other"]}"'
        elif kind == "differs":
            expression = f'{column} <> "{constraint["other"]}"'
        elif kind == "only_with":
            expression = f'{column} is null or "{constraint["other"]}" is not null'
        elif kind == "one_of":
            expression = f"{column} in ({literals(constraint['values'])})"
        elif kind == "value_or_prefix":
            prefix = literal(constraint["prefix"])
            expression = (
                f"{column} in ({literals(constraint['values'])}) or "
                f"(starts_with({column}, {prefix}) and length({column}) > {len(constraint['prefix'])})"
            )
        else:
            raise SqlError(f"{table} : contrainte inconnue « {kind} »")
    return f"  check ({expression})"


def column_sql(table, name, schema, mandatory):
    if "anyOf" in schema:
        typed = [s for s in schema["anyOf"] if s.get("type") != "null"]
        if len(typed) != 1:
            raise SqlError(f"{table}.{name} : type non pris en charge")
        schema = typed[0]
    kind = schema.get("type")
    if kind == "integer" and "minimum" not in schema:
        return f'  "{name}" bigint{" not null" if mandatory else ""}'
    if kind == "integer":
        sql, check = "bigint", f'"{name}" >= 0'
    elif kind == "string":
        sql, check = "text", f'length("{name}") > 0'
    elif kind in ("boolean", "array"):
        not_null = " not null" if mandatory else ""
        return f'  "{name}" {"boolean" if kind == "boolean" else "jsonb"}{not_null}'
    else:
        raise SqlError(f"{table}.{name} : type non pris en charge")
    not_null = " not null" if mandatory else ""
    return f'  "{name}" {sql}{not_null} check ({check})'


def table_sql(table, schema):
    lines = ['  "rang" bigint not null check ("rang" >= 0)']
    constraints = schema.get("x-constraints", [])
    required = set(schema.get("required", []))
    required |= {c["column"] for c in constraints if c["kind"] == "required"}
    if any(c["kind"] == "sourced" for c in constraints):
        required |= {"statut", "source"}
    lines += [column_sql(table, name, s, name in required) for name, s in schema["properties"].items()]
    if not schema.get("x-primary-key"):
        raise SqlError(f"{table} : clé primaire absente")
    lines.append(f"  primary key ({quoted(schema['x-primary-key'])})")
    lines += [f"  unique ({quoted(columns)})" for columns in schema.get("x-unique", [])]
    # La lecture se fait par `rang` : son ordre doit être total.
    lines.append('  unique ("rang")')
    lines += [sql for sql in (constraint_sql(table, c) for c in constraints) if sql]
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
