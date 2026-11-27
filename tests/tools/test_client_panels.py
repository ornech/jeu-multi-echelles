"""Client panels (specs/noyau/client-panneaux.md): examples and catalogues. The other
requirements are tested in client/tests/run_tests.gd."""

import json
import re
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[2]


def catalogue(path):
    """The msgid to msgstr pairs of a .po file written one string per line."""
    text = (ROOT / path).read_text(encoding="utf-8")
    pairs = re.findall(r'^msgid "(.+)"\nmsgstr "(.*)"$', text, re.MULTILINE)
    return dict(pairs)


class ClientPanels(unittest.TestCase):
    def test_pn_t01_every_example_conforms_to_the_schema_of_its_view(self):
        examples = sorted((ROOT / "client/examples").glob("*.json"))
        self.assertTrue(examples)
        for example in examples:
            with self.subTest(example=example.name):
                view = json.loads(example.read_text(encoding="utf-8"))
                schema = ROOT / "schemas/views" / f"{view['view']}.schema.json"
                validator = Draft202012Validator(json.loads(schema.read_text(encoding="utf-8")))
                self.assertEqual([], [e.message for e in validator.iter_errors(view)])

    def test_pn_t08_shared_identifiers_have_the_same_translation(self):
        client = catalogue("client/locale/fr.po")
        root = catalogue("locale/fr.po")
        shared = client.keys() & root.keys()
        self.assertIn("view.position", shared)
        for identifier in sorted(shared):
            with self.subTest(identifier=identifier):
                self.assertEqual(root[identifier], client[identifier])


if __name__ == "__main__":
    unittest.main()
