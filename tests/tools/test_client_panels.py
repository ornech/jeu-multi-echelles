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


class ClientFeed(unittest.TestCase):
    """The view agent (specs/noyau/client-connexion.md): its identifiers and its limits. The
    other requirements are tested in client/tests/run_tests.gd."""

    IDENTIFIERS = [
        "client.view.position",
        "client.view.logbook",
        "client.feed_configure",
        "client.feed_failed",
        "client.feed_unreadable",
        "client.connection_failed",
        "client.unexpected_reply",
        "client.key.io",
        "client.key.malformed",
        "client.key.permissions_too_open",
        "client.certificate_unreadable",
        "auth.unknown_device",
        "auth.bad_proof",
        "auth.replayed_counter",
        "auth.no_character",
        "auth.offer_mismatch",
        "protocol.unsupported_version",
        "protocol.unsupported_format",
        "protocol.malformed",
        "character.unknown",
        "logbook.reader_not_rights_holder",
        "entity.unnamed",
        "place.unnamed",
    ]

    def test_cx_t06_every_feed_identifier_is_translated(self):
        client = catalogue("client/locale/fr.po")
        self.assertEqual([i for i in self.IDENTIFIERS if i not in client], [])

    def test_cx_t07_no_signature_or_protocol_message_in_gdscript(self):
        forbidden = re.compile(
            r"\bed25519\b|\bCrypto(Key)?\b|\bchallenge\b|\bSigningKey\b|\bproof\b"
            r"|auth\.response|hello\.accepted"
        )
        # The client itself; its tests hold these words as fixtures.
        scripts = sorted(list((ROOT / "client/scripts").rglob("*.gd"))
                         + list((ROOT / "client/panels").rglob("*.gd")))
        self.assertTrue(scripts)
        offenders = []
        for script in scripts:
            for match in forbidden.finditer(script.read_text(encoding="utf-8")):
                offenders.append(f"{script.relative_to(ROOT)}: {match.group(0)}")
        self.assertEqual([], offenders)


if __name__ == "__main__":
    unittest.main()
