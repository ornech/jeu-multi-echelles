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


class ClientVessel(unittest.TestCase):
    """The vessel view (specs/noyau/vue-du-vaisseau.md): panels and agent identifiers, and the
    keys of the system categories."""

    TEMPLATES = [
        "view.vessel",
        "view.vessel.module_places",
        "view.vessel.properties",
        "view.vessel.property",
        "view.vessel.property_class",
        "view.vessel.systems",
        "view.vessel.count",
        "view.vessel.modules",
    ]

    def test_vv_t09_every_identifier_shown_by_the_panel_and_the_agent_is_translated(self):
        """VV-T09: each identifier of the panel and of the agent is in the client catalogue."""
        client = catalogue("client/locale/fr.po")
        view = json.loads((ROOT / "client/examples/vessel.json").read_text(encoding="utf-8"))
        identifiers = self.TEMPLATES + [
            "client.view.vessel",
            "vessel.not_aboard",
            "vessel.incomplete",
            view["class_designation"],
        ]
        for prop in view["properties"]:
            identifiers += [prop["designation"], prop["unit"]]
        for category in view["categories"]:
            identifiers.append("system_category." + category["category"])
            identifiers += [system["designation"] for system in category["systems"]]
        identifiers += [module["designation"] for module in view["modules"]]
        self.assertEqual([], [i for i in identifiers if i not in client])

    def test_vv_t10_every_system_category_has_its_key_in_both_catalogues(self):
        """VV-T10: each category of the system catalogue has `system_category.<id>`."""
        categories = json.loads(
            (ROOT / "data/catalogue/systemes.json").read_text(encoding="utf-8"))
        self.assertTrue(categories)
        client = catalogue("client/locale/fr.po")
        root = catalogue("locale/fr.po")
        for category in categories:
            identifier = "system_category." + category["id"]
            with self.subTest(category=category["id"]):
                self.assertIn(identifier, client)
                self.assertIn(identifier, root)


class ClientAboard(unittest.TestCase):
    """The aboard view (specs/noyau/bord-du-vaisseau.md, BV-T09): every label its settings can
    show, and every refusal of a move, is translated; the room names and the refusals are the same
    in both catalogues. No genre is named here: they come from the settings and the example."""

    def test_bv_t09_every_aboard_identifier_is_translated(self):
        client = catalogue("client/locale/fr.po")
        root = catalogue("locale/fr.po")
        settings = json.loads((ROOT / "client/data/bord.json").read_text(encoding="utf-8"))
        plan = json.loads(
            (ROOT / "client/examples/vessel.json").read_text(encoding="utf-8"))["plan"]
        categories = json.loads(
            (ROOT / "data/catalogue/systemes.json").read_text(encoding="utf-8"))
        shared = []
        for piece in plan["pieces"]:
            look = settings["genres"].get(piece["kind"], settings["default"])
            label = look.get("label", settings["default"]["label"])
            if "{module}" in label and "module" not in piece:
                shared.append(look["label_empty"])
            elif "{category}" in label:
                shared.extend(
                    label.format(category=category["id"]) for category in categories)
            elif "{module}" not in label:
                shared.append(label.format(kind=piece["kind"]))
        presence = [key for key in root if key.startswith("presence.")]
        self.assertTrue(presence, "no refusal of a move in the root catalogue")
        for identifier in shared + presence:
            with self.subTest(identifier=identifier):
                self.assertIn(identifier, client)
                self.assertIn(identifier, root)
                self.assertEqual(client[identifier], root[identifier])
        aboard = [key for key in client if key.startswith("client.aboard.")]
        self.assertTrue(aboard, "no text of the aboard view in the client catalogue")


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
        "client.home_missing",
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


class ClientSpeech(unittest.TestCase):
    """The speech of the crew (specs/noyau/paroles-de-l-equipage.md)."""

    def test_pl_t08_every_key_and_variant_is_translated(self):
        client = catalogue("client/locale/fr.po")
        rows = json.loads((ROOT / "data/catalogue/parole.json").read_text(encoding="utf-8"))
        self.assertTrue(rows)
        for row in rows:
            for variant in range(1, row["variantes"] + 1):
                identifier = f"speech.{row['id']}.{variant}"
                with self.subTest(identifier=identifier):
                    self.assertTrue(client.get(identifier))
