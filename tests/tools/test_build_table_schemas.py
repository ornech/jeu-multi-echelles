"""Tests de tools/build_table_schemas.py : règles de génération et fraîcheur des schémas."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import build_table_schemas as bts  # noqa: E402

HEADER = "this relation name\tattribute\toptionality\tunicities\tnature\tis primary\tadjacent source\touter source\tassociation name\tdatatype\tleg note\n"


def tsv(*rows):
    return HEADER + "".join("\t".join(r) + "\n" for r in rows)


def row(table, attribute, optionality="", unicities="", nature="normal_attribute", source="", association=""):
    return (table, attribute, optionality, unicities, nature, "", source, source, association, "", "")


class RuleTests(unittest.TestCase):
    def schema(self, *rows):
        return bts.build_schema("T", [dict(zip(HEADER.rstrip("\n").split("\t"), r)) for r in rows])

    def test_primary_key_is_id(self):
        s = self.schema(row("T", "id t", "!", nature="primary_key"))
        self.assertEqual(s["properties"]["id"], {"type": "integer", "minimum": 0})
        self.assertEqual(s["required"], ["id"])
        self.assertEqual(s["x-primary-key"], ["id"])
        self.assertFalse(s["additionalProperties"])

    def test_mandatory_foreign_key_is_required_and_optional_one_accepts_null(self):
        s = self.schema(
            row("T", "id l", "!", nature="foreign_key", source="LIEU", association="SE_TROUVER"),
            row("T", "id l", "?", nature="foreign_key", source="LIEU", association="AMARRER"),
        )
        self.assertEqual(s["required"], ["se_trouver"])
        self.assertIn({"type": "null"}, s["properties"]["amarrer"]["anyOf"])
        self.assertEqual(s["x-references"], {"se_trouver": "lieu", "amarrer": "lieu"})

    def test_names_are_ascii_lowercase_and_outer_attributes_carry_the_association(self):
        s = self.schema(
            row("T", "identité permanente"),
            row("T", "tick d installation", nature="outer_attribute", association="INSTALLER_VERSION"),
        )
        self.assertIn("identite_permanente", s["properties"])
        self.assertEqual(s["properties"]["installer_version_tick_d_installation"]["type"], "string")

    def test_a_ligature_is_written_in_ascii(self):
        self.assertIn("manoeuvre", self.schema(row("T", "manœuvre"))["properties"])

    def test_a_constraint_on_an_absent_column_is_refused(self):
        rows = [dict(zip(HEADER.rstrip("\n").split("\t"), row("BIEN", "id bien", "!", nature="primary_key")))]
        with self.assertRaises(bts.SchemaError):
            bts.build_schema("BIEN", rows)

    # QD-T01 (QD-I1)
    def test_every_declared_constraint_is_in_the_committed_schemas(self):
        files = bts.generate(bts.TSV.read_text(encoding="utf-8"))
        schemas = {n.removesuffix(".schema.json"): json.loads(text) for n, text in files.items()}
        self.assertLessEqual(set(bts.CONSTRAINTS), set(schemas))
        for name, schema in schemas.items():
            self.assertEqual(schema["x-constraints"], bts.CONSTRAINTS.get(name, []), name)

    # QD-T11: the expected units are declared once, in the citing table.
    def test_expected_units_are_in_the_committed_schemas(self):
        files = bts.generate(bts.TSV.read_text(encoding="utf-8"))
        schemas = {n.removesuffix(".schema.json"): json.loads(text) for n, text in files.items()}
        self.assertLessEqual(set(bts.CITED_UNITS), set(schemas))
        for name, schema in schemas.items():
            self.assertEqual(schema.get("x-cited-units", {}), bts.CITED_UNITS.get(name, {}), name)
            cited = [c for c, target in schema["x-references"].items() if target == "valeur_sourcee"]
            self.assertEqual(sorted(schema.get("x-cited-units", {})), sorted(cited), name)

    # QD-T15: the hand-written schema of the time parameters lists the same statuses.
    def test_the_time_parameters_know_the_same_statuses(self):
        schema = json.loads((REPO / "schemas/parametres/temps.schema.json").read_text(encoding="utf-8"))
        self.assertEqual(schema["properties"]["statut"]["enum"], bts.STATUSES)

    def test_every_committed_name_is_ascii(self):
        for text in bts.generate(bts.TSV.read_text(encoding="utf-8")).values():
            for name in json.loads(text)["properties"]:
                self.assertTrue(name.isascii(), name)

    def test_ticks_and_the_synchronisation_date_are_integers(self):
        schemas = bts.generate(bts.TSV.read_text(encoding="utf-8"))
        for table, column in (
            ("alarme", "tick"),
            ("annotation", "tick"),
            ("entree", "tick"),
            ("segment_trajectoire", "tick_de_debut"),
            ("robot", "servir_journal_date_de_synchronisation"),
        ):
            schema = json.loads(schemas[f"{table}.schema.json"])["properties"][column]
            self.assertEqual(schema, {"type": "integer", "minimum": 0}, f"{table}.{column}")

    def test_ex_foreign_key_is_a_string(self):
        s = self.schema(row("T", "id compte", "?", "1", "ex_foreign_key", "JOUEUR", "CONTRÔLER"))
        self.assertEqual(s["properties"]["controler"]["anyOf"][0]["type"], "string")
        self.assertEqual(s["x-unique"], [["controler"]])

    def test_composite_key_is_all_required_and_reflexive_association_is_numbered(self):
        s = self.schema(
            row("T", "id i", "!", nature="primary_foreign_key", source="INTERFACE"),
            row("T", "id i", "!", nature="primary_foreign_key", source="INTERFACE"),
        )
        self.assertEqual(s["required"], ["interface", "interface_2"])
        self.assertNotIn("id", s["properties"])

    def test_duplicate_column_is_refused(self):
        with self.assertRaises(bts.SchemaError):
            self.schema(row("T", "nom"), row("T", "nom"))

    def test_unknown_nature_is_refused(self):
        with self.assertRaises(bts.SchemaError):
            self.schema(row("T", "x", nature="weird"))


class RepositoryTests(unittest.TestCase):
    def test_committed_schemas_are_up_to_date(self):
        expected = bts.generate(bts.TSV.read_text(encoding="utf-8"))
        self.assertEqual(bts.stale_files(expected), [])

    def test_old_technical_offers_can_omit_the_issuer(self):
        expected = bts.generate(bts.TSV.read_text(encoding="utf-8"))
        schema = json.loads(expected["contrat_de_livraison.schema.json"])
        self.assertIn("emetteur", schema["properties"])
        self.assertNotIn("emetteur", schema["required"])
        self.assertEqual(schema["x-references"]["emetteur"], "organisation")

    def test_stale_schema_is_detected(self):
        expected = {"a.schema.json": "{}\n"}
        with tempfile.TemporaryDirectory() as d:
            out = Path(d)
            self.assertEqual(bts.stale_files(expected, out), ["a.schema.json"])
            (out / "a.schema.json").write_text("{}\n")
            self.assertEqual(bts.stale_files(expected, out), [])
            (out / "b.schema.json").write_text("{}\n")
            self.assertEqual(bts.stale_files(expected, out), ["b.schema.json"])

    def test_catalogue_tables_exist_in_the_mld(self):
        names = {r["this relation name"] for r in bts.read_rows(bts.TSV.read_text(encoding="utf-8"))}
        self.assertLessEqual(bts.CATALOGUE_TABLES, names)


if __name__ == "__main__":
    unittest.main()
