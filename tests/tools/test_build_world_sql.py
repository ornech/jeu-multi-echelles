"""Tests de tools/build_world_sql.py (WD-T07, WD-I4) : correspondance schéma de table → SQL et fraîcheur."""

import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import build_world_sql as bws  # noqa: E402

INTEGER = {"type": "integer", "minimum": 0}
TEXT = {"type": "string", "minLength": 1}


def table(properties, required=("id",), primary=("id",), references=None, unique=()):
    return {
        "properties": properties,
        "required": list(required),
        "x-primary-key": list(primary),
        "x-references": references or {},
        "x-unique": [list(u) for u in unique],
    }


class RuleTests(unittest.TestCase):
    def sql(self, **schemas):
        return bws.generate(schemas)

    def test_each_table_is_created_in_the_world_schema_with_its_rank(self):
        sql = self.sql(lieu=table({"id": INTEGER}))
        self.assertIn('create table monde."lieu" (\n  "rang" bigint not null check ("rang" >= 0),', sql)

    def test_integer_and_text_columns_carry_their_check(self):
        sql = self.sql(lieu=table({"id": INTEGER, "nom": TEXT}))
        self.assertIn('"id" bigint not null check ("id" >= 0)', sql)
        self.assertIn('"nom" text check (length("nom") > 0)', sql)

    def test_a_mandatory_property_is_not_null_and_a_nullable_one_is_not(self):
        nullable = {"anyOf": [INTEGER, {"type": "null"}]}
        sql = self.sql(lieu=table({"id": INTEGER, "a": INTEGER, "b": nullable}, required=("id", "a")))
        self.assertIn('"a" bigint not null check ("a" >= 0)', sql)
        self.assertIn('"b" bigint check ("b" >= 0)', sql)

    def test_primary_key_and_unicity(self):
        sql = self.sql(r=table({"a": INTEGER, "b": INTEGER, "c": TEXT}, ("a", "b"), ("a", "b"), unique=[("c",)]))
        self.assertIn('primary key ("a", "b")', sql)
        self.assertIn('unique ("c")', sql)

    def test_references_are_deferred_foreign_keys_added_after_every_table(self):
        sql = self.sql(
            a=table({"id": INTEGER, "to_z": INTEGER}, references={"to_z": "z"}),
            z=table({"id": INTEGER}),
        )
        key = 'alter table monde."a" add foreign key ("to_z")\n  references monde."z" ("id") deferrable initially deferred;'
        self.assertIn(key, sql)
        self.assertLess(sql.index('create table monde."z"'), sql.index(key))

    # QD-T01: each form of constraint has its SQL.
    def test_each_form_of_constraint_is_written(self):
        names = ["id", "a", "b", "statut", "source"]
        schema = table({n: INTEGER if n in ("id", "a", "b") else TEXT for n in names})
        pair = {"column": "a", "other": "b"}
        schema["x-constraints"] = [
            {"kind": "required", "column": "a"},
            {"kind": "sourced", "values": ["CHOIX FICTIF", "L'AUTRE"]},
            {"kind": "unique", "columns": ["a", "b"]},
            {"kind": "exactly_one", "columns": ["a", "b"]},
            {"kind": "at_most_one", "columns": ["a", "b"]},
            {"kind": "all_or_none", "columns": ["a", "b"]},
            {"kind": "greater_than", "column": "a", "value": 0},
            {"kind": "less_than", "column": "a", "value": 1000},
            {"kind": "at_most", "column": "a", "value": 7},
            {"kind": "not_above", **pair},
            {"kind": "differs", **pair},
            {"kind": "only_with", **pair},
            {"kind": "one_of", "column": "a", "values": [0, 1]},
            {"kind": "value_or_prefix", "column": "source", "values": ["text"], "prefix": "entity:"},
        ]
        sql = self.sql(t=schema)
        for line in [
            '"a" bigint not null check ("a" >= 0)',
            '"statut" text not null',
            '"source" text not null',
            """check ("statut" in ('CHOIX FICTIF', 'L''AUTRE'))""",
            'unique ("rang")',
            'unique ("a", "b")',
            'check (num_nonnulls("a", "b") = 1)',
            'check (num_nonnulls("a", "b") <= 1)',
            'check (num_nonnulls("a", "b") in (0, 2))',
            'check ("a" > 0)',
            'check ("a" < 1000)',
            'check ("a" <= 7)',
            'check ("a" <= "b")',
            'check ("a" <> "b")',
            'check ("a" is null or "b" is not null)',
            'check ("a" in (0, 1))',
            """check ("source" in ('text') or (starts_with("source", 'entity:') and length("source") > 7))""",
        ]:
            self.assertIn(line, sql)

    def test_an_unknown_form_of_constraint_is_refused(self):
        schema = table({"id": INTEGER})
        schema["x-constraints"] = [{"kind": "new", "column": "id"}]
        with self.assertRaises(bws.SqlError):
            self.sql(t=schema)

    # QD-T01: the columns of the database alone.
    def test_the_tables_of_the_database_alone_are_constrained(self):
        sql = self.sql(lieu=table({"id": INTEGER}))
        for line in [
            '"nom" text primary key check (length("nom") > 0)',
            '"fichier" text primary key check (length("fichier") > 0)',
            """check ("empreinte" ~ '^[0-9a-f]{64}$')""",
        ]:
            self.assertIn(line, sql)

    def test_parameters_keep_their_text_and_imports_their_fingerprint(self):
        sql = self.sql(lieu=table({"id": INTEGER}))
        self.assertIn('"contenu" json not null', sql)
        self.assertIn('create table monde."import"', sql)

    def test_a_boolean_column_has_no_check(self):
        sql = bws.generate({"a": table({"id": INTEGER, "b": {"type": "boolean"}})})
        self.assertIn('"b" boolean', sql)

    def test_unknown_type_missing_key_and_unknown_target_are_refused(self):
        for schemas in (
            {"a": table({"id": {"type": "number"}})},
            {"a": table({"id": INTEGER}, primary=())},
            {"a": table({"id": INTEGER, "x": INTEGER}, references={"x": "absent"})},
        ):
            with self.assertRaises(bws.SqlError):
                bws.generate(schemas)


class RepositoryTests(unittest.TestCase):
    def test_a_stale_file_is_detected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "monde.sql"
            self.assertTrue(bws.is_stale("a", path))
            path.write_text("b", encoding="utf-8")
            self.assertTrue(bws.is_stale("a", path))
            self.assertFalse(bws.is_stale("b", path))

    def test_the_committed_definition_is_up_to_date(self):
        self.assertFalse(bws.is_stale(bws.generate(bws.read_schemas())))


if __name__ == "__main__":
    unittest.main()
