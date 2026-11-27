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

    def test_parameters_keep_their_text_and_imports_their_fingerprint(self):
        sql = self.sql(lieu=table({"id": INTEGER}))
        self.assertIn('"contenu" json not null', sql)
        self.assertIn('create table monde."import"', sql)

    def test_unknown_type_missing_key_and_unknown_target_are_refused(self):
        for schemas in (
            {"a": table({"id": {"type": "boolean"}})},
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
