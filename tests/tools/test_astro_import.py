"""Acceptance tests AST-T01 to AST-T08 of specs/noyau/import-astronomique.md.

Every body and value below is deliberately fictitious.
"""

import contextlib
import copy
import datetime
import hashlib
import io
import json
import math
import struct
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools" / "astro"))

import astro  # noqa: E402
import elements  # noqa: E402
import spk  # noqa: E402
import text_kernel  # noqa: E402
from astro_error import AstroError  # noqa: E402

EPOCH = "3000-01-01"
EPOCH_ET = (datetime.date(3000, 1, 1).toordinal() + 1721424.5 - 2451545.0) * 86400.0
GM = 1.0e5

COMMENTS = [
    "   GM9   1.0e-11   2.0   60000.0",
    "     Zedmoon   901   4.0000000000000E+04   16     15    ZEDMODEL",
]

TEXT_KERNEL = r"""
Comment block: BODY900_RADII = ( 1 1 1 )
\begindata
BODY900_RADII = ( 70 70 70 )
BODY900_RADII = ( 7.0D1, 6.0D1, +5.0D1 )
BODY900_PM    = ( 10.0  3.6D+2  0. )
BODY909_PM    = ( 10.0
                  -180.0  0. )
\begintext
BODY900_RADII = ( 2 2 2 )
"""

SBDB = {
    "signature": {"version": "1.0"},
    "count": 2,
    "fields": ["spkid", "full_name", "epoch", "equinox", "e", "a", "i", "om", "w", "ma", "n",
               "diameter", "albedo", "spec_B", "spec_T", "rot_per"],
    "data": [
        [7001, "  Zed A ", "100.5", "J2000", "0.1", "2.0", "3", "4", "5", "6", "0.5",
         "50.0", "0.25", "Z", "Y", "12.5"],
        [7002, "Zed B", "100.5", "J2000", "0.2", "3.0", "3", "4", "5", "6", "0.25",
         "", None, None, None, None],
    ],
}


def spk_bytes(segments, comments=(), kind=2, frame=1):
    """A little-endian SPK file; segments are (target, center, [(mid, radius, x, y, z)])."""
    comment = ("\0".join(comments) + "\0\x04").encode("latin-1")
    comment_records = [comment[at:at + 1000].ljust(1024, b" ")
                       for at in range(0, len(comment), 1000)]
    summary_record = 2 + len(comment_records)
    address = (summary_record + 1) * 1024 // 8 + 1
    summaries, data = b"", b""
    for target, center, records in segments:
        size = 2 + 3 * len(records[0][2])
        values = []
        for mid, radius, x, y, z in records:
            values += [mid, radius, *x, *y, *z]
        start = records[0][0] - records[0][1]
        end = records[-1][0] + records[-1][1]
        values += [start, 2 * records[0][1], size, len(records)]
        summaries += struct.pack("<dd6i", start, end, target, center, frame, kind,
                                 address, address + len(values) - 1)
        data += struct.pack(f"<{len(values)}d", *values)
        address += len(values)
    head = (b"DAF/SPK " + struct.pack("<ii", 2, 6) + b" " * 60
            + struct.pack("<iii", summary_record, summary_record, address) + b"LTL-IEEE")
    summary = struct.pack("<ddd", 0, 0, len(segments)) + summaries
    return (head.ljust(1024, b"\0") + b"".join(comment_records)
            + summary.ljust(1024, b"\0") + b" " * 1024 + data)


def circle(radius_km, gm):
    """One record giving, at the epoch, the state of a circular orbit of radius radius_km."""
    half = 1000.0
    speed = math.sqrt(gm / radius_km)
    return [(EPOCH_ET, half, [radius_km, 0.0], [0.0, speed * half], [0.0, 0.0])]


class Fixture:
    def __init__(self, directory):
        self.root = Path(directory)
        self.files = self.root / "files"
        self.files.mkdir()
        self.out = self.root / "out" / "export.json"
        self.bibliography = self.root / "sources.bib"
        self.bibliography.write_text("@misc{zedkey,\n}\n", "utf-8")
        self.contents = {
            "orbits": spk_bytes(
                [(9, 900, circle(1.0e6, GM)), (901, 9, circle(2.0e3, GM))], COMMENTS
            ),
            "physics": TEXT_KERNEL.encode("latin-1"),
            "rocks": copy.deepcopy(SBDB),
        }
        self.entry = {
            "fichiers": [],
            "constantes": [
                {"id": "au_m", "valeur": "1000000", "statut": "CHOIX FICTIF", "cle": "zedkey"},
                {"id": "obliquity_arcsec", "valeur": "0",
                 "statut": "DÉCISION DE CONCEPTION"},
            ],
            "provisoire": [{"id": "zed_rule", "remplace_par": "zed", "concerne": "*"}],
            "noyau_physique": "physics",
            "asteroides": {"source": "rocks", "centre": "zedstar"},
            "corps": [
                {"id": "zedstar", "type": "star", "physical_code": 900},
                {"id": "zedplanet", "type": "planet", "centre": "zedstar", "physical_code": 909,
                 "orbit": {"file": "orbits", "target": 9, "center": 900,
                           "gm": [["orbits", "GM9"], ["orbits", "901"]]}},
            ],
        }

    def prepare(self):
        """Writes the files and pins their fingerprints in the entry."""
        self.entry["fichiers"] = []
        for file_id, content in self.contents.items():
            data = content if isinstance(content, bytes) else json.dumps(content).encode()
            (self.files / file_id).write_bytes(data)
            self.entry["fichiers"].append({
                "id": file_id, "nom": file_id, "cle": "zedkey", "consultee_le": "3000-01-01",
                "sha256": hashlib.sha256(data).hexdigest(), "statut": "CHOIX FICTIF",
            })

    def run(self, epoch=EPOCH):
        """Runs the command on the files as they are; returns code, stdout, stderr."""
        entry = self.root / "entry.json"
        entry.write_text(json.dumps(self.entry), "utf-8")
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = astro.main(
                ["--files", str(self.files), "--epoch", epoch, "--out", str(self.out),
                 "--entry", str(entry)],
                bibliography=self.bibliography,
            )
        return code, out.getvalue(), err.getvalue()


class ImportCase(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.fixture = Fixture(directory.name)
        self.fixture.prepare()

    def export(self):
        code, _, err = self.fixture.run()
        self.assertEqual(code, 0, err)
        document = json.loads(self.fixture.out.read_text("utf-8"))
        return document, {body["id"]: body for body in document["corps"]}

    def assert_refused(self, expected, **options):
        code, _, err = self.fixture.run(**options)
        self.assertEqual(code, 1, "the export should have been refused")
        self.assertIn(expected, err)
        self.assertFalse(self.fixture.out.exists())


# AST-T01
class PinnedFiles(ImportCase):
    def test_t01_modified_file_is_refused_and_the_export_is_kept(self):
        self.export()
        before = self.fixture.out.read_bytes()
        path = self.fixture.files / "physics"
        path.write_bytes(path.read_bytes() + b"\n")
        code, _, err = self.fixture.run()
        self.assertEqual(code, 1)
        self.assertIn("physics", err)
        self.assertEqual(self.fixture.out.read_bytes(), before)
        self.assertEqual(list(self.fixture.out.parent.iterdir()), [self.fixture.out])

    def test_t01_missing_file_is_refused(self):
        (self.fixture.files / "rocks").unlink()
        self.assert_refused("rocks")


# AST-T02
class Spk(unittest.TestCase):
    def setUp(self):
        first = (10.0, 10.0, [1.0, 2.0, 3.0], [4.0, 0.0, 0.0], [0.0, 0.0, 1.0])
        second = (30.0, 10.0, [100.0, 10.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        parent = (20.0, 20.0, [1000.0, 20.0, 0.0], [2000.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        self.data = spk_bytes([(901, 9, [first, second]), (9, 0, [parent])])

    def test_t02_position_and_velocity_equal_hand_computed_values(self):
        file = spk.SpkFile(self.data, "zed.bsp")
        # First record at s = 0.5: x = 1 + 2 s + 3 (2 s2 - 1), dx = (2 + 12 s) / 10.
        position, velocity = file.relative_state(901, 9, 15.0)
        self.assertEqual(position, [0.5, 4.0, -0.5])
        self.assertEqual(velocity, [0.8, 0.0, 0.2])
        # Second record at s = -0.5.
        position, velocity = file.relative_state(901, 9, 25.0)
        self.assertEqual(position, [95.0, 0.0, 0.0])
        self.assertEqual(velocity, [1.0, 0.0, 0.0])

    def test_t02_chain_of_centers_is_added_up(self):
        file = spk.SpkFile(self.data, "zed.bsp")
        # Parent at s = -0.25: x = 995, dx = 1.
        position, velocity = file.relative_state(901, 0, 15.0)
        self.assertEqual(position, [995.5, 2004.0, -0.5])
        self.assertEqual(velocity, [1.8, 0.0, 0.2])

    def test_t02_other_type_frame_or_date_is_refused(self):
        record = [(0.0, 10.0, [1.0, 0.0], [0.0, 0.0], [0.0, 0.0])]
        for options, date in (({"kind": 3}, 0.0), ({"frame": 17}, 0.0), ({}, 11.0)):
            with self.subTest(options=options, date=date):
                file = spk.SpkFile(spk_bytes([(9, 0, record)], **options), "zed.bsp")
                with self.assertRaisesRegex(AstroError, "zed.bsp"):
                    file.relative_state(9, 0, date)


# AST-T03
class Fields(ImportCase):
    def test_t03_empty_optional_fields_are_absent(self):
        _, bodies = self.export()
        bare = bodies["ast-7002"]
        for field in ("size", "composition", "rotation"):
            self.assertNotIn(field, bare)
        self.assertNotIn("orbit", bodies["zedstar"])
        self.assertNotIn("centre", bodies["zedstar"])
        self.assertNotIn("name", bodies["zedplanet"])
        self.assertNotIn("composition", bodies["zedplanet"])
        # The text kernel gives no radii for code 909.
        self.assertNotIn("size", bodies["zedplanet"])

    def test_t03_partial_composition_keeps_only_published_values(self):
        self.fixture.contents["rocks"]["data"][1][12] = "0.5"
        self.fixture.prepare()
        _, bodies = self.export()
        self.assertEqual(bodies["ast-7002"]["composition"], {"albedo": 0.5, "source": "rocks"})

    def test_published_fields_are_exported(self):
        document, bodies = self.export()
        rock = bodies["ast-7001"]
        self.assertEqual(rock["name"], "Zed A")
        self.assertEqual(rock["orbit"]["a_km"], 2000.0)
        self.assertEqual(rock["orbit"]["epoch_jd_tdb"], 100.5)
        self.assertEqual(rock["size"], {"mean_radius_km": 25.0, "source": "rocks"})
        self.assertEqual(rock["composition"]["spectral_class_smass"], "Z")
        self.assertEqual(rock["rotation"]["period_hours"], 12.5)
        self.assertEqual(bodies["zedstar"]["size"]["radii_km"], [70.0, 60.0, 50.0])
        planet = bodies["zedplanet"]["orbit"]
        self.assertAlmostEqual(planet["a_km"], 1.0e6, delta=1e-3)
        self.assertAlmostEqual(planet["e"], 0.0, delta=1e-9)
        self.assertEqual(document["provisoire"][0]["concerne"],
                         ["ast-7001", "ast-7002", "zedplanet"])
        self.assertEqual([b["id"] for b in document["corps"]], sorted(bodies))

    def test_asteroid_count_is_accepted_and_printed(self):
        code, out, _ = self.fixture.run()
        self.assertEqual(code, 0)
        self.assertIn("asteroid: 2", out)

    def test_epoch_outside_coverage_names_the_file(self):
        self.assert_refused("orbits", epoch="3001-01-01")


# AST-T04 AST-T05
class Refusals(ImportCase):
    def check(self, expected, change):
        saved = copy.deepcopy((self.fixture.contents, self.fixture.entry))
        change(self.fixture)
        self.assert_refused(expected)
        self.fixture.contents, self.fixture.entry = saved

    def test_t04_incomplete_or_inconsistent_input_is_refused(self):
        def rows(f):
            return f.contents["rocks"]["data"]

        def orbit(f):
            return f.entry["corps"][1]["orbit"]

        cases = {
            "missing field": ("ast-7001", lambda f: rows(f)[0].__setitem__(5, None)),
            "signature": ("version 2.0",
                          lambda f: f.contents["rocks"]["signature"].update(version="2.0")),
            "count": ("3 rows announced", lambda f: f.contents["rocks"].update(count=3)),
            "frame": ("ast-7002", lambda f: rows(f)[1].__setitem__(3, "B1950")),
            "repeated id": ("ast-7001", lambda f: rows(f)[1].__setitem__(0, 7001)),
            "central body": ("nowhere",
                             lambda f: f.entry["corps"][1].update(centre="nowhere")),
            "parameter": ("GM7", lambda f: orbit(f).update(gm=[["orbits", "GM7"]])),
            "body code": ("zedplanet", lambda f: orbit(f).update(target=555)),
        }
        for name, (expected, change) in cases.items():
            with self.subTest(name):
                def apply(fixture, change=change):
                    change(fixture)
                    fixture.prepare()
                self.check(expected, apply)

    def test_t05_provenance_is_checked(self):
        cases = {
            "status of a file": ("unknown status",
                                 lambda f: f.entry["fichiers"][0].update(statut="ZED")),
            "status of a constant": ("unknown status",
                                     lambda f: f.entry["constantes"][0].update(statut="ZED")),
            "unknown source": ("unknown source ghost",
                               lambda f: f.entry["asteroides"].update(source="ghost")),
            "unknown orbit source": ("unknown source ghost",
                                     lambda f: f.entry["corps"][1]["orbit"].update(file="ghost")),
            "key of a file": ("nokey", lambda f: f.entry["fichiers"][0].update(cle="nokey")),
            "key of a constant": ("nokey",
                                  lambda f: f.entry["constantes"][1].update(cle="nokey")),
            "key required": ("missing bibliography key",
                             lambda f: f.entry["constantes"][0].pop("cle")),
        }
        for name, (expected, change) in cases.items():
            with self.subTest(name):
                self.check(expected, change)

    def test_every_key_of_the_entry_file_is_in_the_bibliography(self):
        entry = json.loads(astro.DEFAULT_ENTRY.read_text("utf-8"))
        keys = astro.bibliography_keys(astro.BIBLIOGRAPHY)
        for item in entry["fichiers"] + entry["constantes"]:
            astro.check_provenance(item, item["id"], keys, key_required=False)


# AST-T06
class Reproducibility(ImportCase):
    def test_t06_two_exports_are_identical(self):
        self.export()
        first = self.fixture.out.read_bytes()
        self.export()
        self.assertEqual(self.fixture.out.read_bytes(), first)


def state_from(a, e, i, node, periapsis, mean, gm):
    """Forward computation, written independently of the tool (angles in degrees)."""
    i, node, periapsis, mean = map(math.radians, (i, node, periapsis, mean))
    eccentric = mean
    for _ in range(60):
        eccentric -= (eccentric - e * math.sin(eccentric) - mean) / (1 - e * math.cos(eccentric))
    rate = math.sqrt(gm / a ** 3) / (1 - e * math.cos(eccentric))
    b = a * math.sqrt(1 - e * e)
    plane = (
        (a * (math.cos(eccentric) - e), b * math.sin(eccentric)),
        (-a * math.sin(eccentric) * rate, b * math.cos(eccentric) * rate),
    )
    result = []
    for x, y in plane:
        x, y = (x * math.cos(periapsis) - y * math.sin(periapsis),
                x * math.sin(periapsis) + y * math.cos(periapsis))
        y, z = y * math.cos(i), y * math.sin(i)
        result.append([x * math.cos(node) - y * math.sin(node),
                       x * math.sin(node) + y * math.cos(node), z])
    return result


# AST-T07
class Elements(unittest.TestCase):
    def test_t07_known_elements_are_recovered(self):
        cases = {
            "general": (5000.0, 0.3, 40.0, 110.0, 250.0, 200.0),
            "near parabolic": (5000.0, 0.95, 120.0, 300.0, 10.0, 3.0),
            "inclined circle": (5000.0, 0.0, 30.0, 45.0, 0.0, 70.0),
            "reference plane": (5000.0, 0.2, 0.0, 0.0, 80.0, 300.0),
            "retrograde plane": (5000.0, 0.2, 180.0, 0.0, 80.0, 300.0),
            "circle in plane": (5000.0, 0.0, 0.0, 0.0, 0.0, 123.0),
        }
        for name, case in cases.items():
            with self.subTest(name):
                found = elements.from_state(*state_from(*case, GM), GM)
                self.assertAlmostEqual(found["a_km"], case[0], delta=1e-6)
                self.assertAlmostEqual(found["e"], case[1], delta=1e-9)
                angles = ("i_deg", "node_deg", "peri_arg_deg", "mean_anomaly_deg")
                for key, expected in zip(angles, case[2:]):
                    gap = (found[key] - expected + 180.0) % 360.0 - 180.0
                    self.assertAlmostEqual(gap, 0.0, delta=1e-6, msg=key)
                motion = math.degrees(math.sqrt(GM / case[0] ** 3)) * 86400.0
                self.assertAlmostEqual(found["mean_motion_deg_per_day"] / motion, 1.0, delta=1e-9)

    def test_t07_open_orbit_is_refused(self):
        escape = math.sqrt(2 * GM / 1000.0)
        with self.assertRaisesRegex(AstroError, "not closed"):
            elements.from_state([1000.0, 0.0, 0.0], [0.0, 1.1 * escape, 0.0], GM)

    def test_ecliptic_rotation_turns_about_the_x_axis(self):
        turned = elements.to_ecliptic([1.0, 0.0, 1.0], 90 * 3600.0)
        for found, expected in zip(turned, [1.0, 1.0, 0.0]):
            self.assertAlmostEqual(found, expected)


class MalformedInputs(ImportCase):
    """Defensive refusals: never a wrong value, an endless loop or a partial export."""

    def refused(self, expected, action):
        with self.assertRaisesRegex(AstroError, expected):
            action()

    def test_unusable_spk_files_are_refused(self):
        record = [(0.0, 10.0, [1.0, 0.0], [0.0, 0.0], [0.0, 0.0])]
        good = spk_bytes([(9, 0, record), (7, 8, record)])
        looping = bytearray(good)
        first = struct.unpack_from("<i", good, 76)[0]
        struct.pack_into("<d", looping, (first - 1) * 1024, float(first))
        other_format = good[:8] + struct.pack("<ii", 2, 5) + good[16:]
        for expected, data in (
            ("not a little-endian", b"zed" * 400),
            ("summary format", other_format),
            ("summary chain", bytes(looping)),
            ("truncated", good[:1024] + b"\0" * 8),
        ):
            with self.subTest(expected):
                self.refused(expected, lambda: spk.SpkFile(data, "zed.bsp"))
        file = spk.SpkFile(good, "zed.bsp")
        self.refused("not connected", lambda: file.relative_state(9, 7, 0.0))
        circular = spk.SpkFile(spk_bytes([(9, 8, record), (8, 9, record)]), "zed.bsp")
        self.refused("loop", lambda: circular.relative_state(9, 8, 0.0))
        cut = spk.SpkFile(good[:-8], "zed.bsp")
        self.refused("unreadable segment", lambda: cut.relative_state(7, 8, 0.0))

    def test_ambiguous_or_meaningless_values_are_refused(self):
        twice = spk_bytes([], ["   GM9  1.0  2.0  3.0", "   GM9  1.0  2.0  4.0"])
        self.refused("ambiguous", lambda: spk.SpkFile(twice, "zed.bsp").gm("GM9"))
        self.refused("not numeric",
                     lambda: text_kernel.numbers({"ZED": ["many"]}, "ZED"))
        self.refused("degenerate", lambda: elements.from_state([0, 0, 0], [1, 0, 0], GM))

    def test_inconsistent_inputs_are_refused(self):
        def physics(old, new):
            def change(f):
                f.contents["physics"] = f.contents["physics"].replace(old, new)
            return change

        def rows(f):
            return f.contents["rocks"]["data"]

        cases = {
            "declared twice": lambda f: None,
            "three positive radii": physics(b"+5.0D1", b""),
            "no rotation rate": physics(b"-180.0", b"0.0"),
            "does not match the columns": lambda f: rows(f)[0].pop(),
            "not closed": lambda f: rows(f)[0].__setitem__(4, "1.5"),
            "not a number": lambda f: rows(f)[0].__setitem__(5, "far"),
            "not a finite number": lambda f: rows(f)[0].__setitem__(5, "inf"),
            "unreadable small-body answer": lambda f: f.contents["rocks"].pop("fields"),
            "unknown body ghost": lambda f: f.entry["provisoire"][0].update(concerne=["ghost"]),
        }
        for expected, change in cases.items():
            with self.subTest(expected):
                saved = copy.deepcopy((self.fixture.contents, self.fixture.entry))
                change(self.fixture)
                self.fixture.prepare()
                if expected == "declared twice":
                    self.fixture.entry["fichiers"].append(self.fixture.entry["fichiers"][0])
                self.assert_refused(expected)
                self.fixture.contents, self.fixture.entry = saved


# AST-T08
class TextKernel(ImportCase):
    def test_t08_comments_ignored_last_assignment_kept_d_exponents_read(self):
        variables = text_kernel.parse(TEXT_KERNEL)
        self.assertEqual(text_kernel.numbers(variables, "BODY900_RADII"), [70.0, 60.0, 50.0])
        self.assertEqual(text_kernel.numbers(variables, "BODY900_PM"), [10.0, 360.0, 0.0])
        self.assertIsNone(text_kernel.numbers(variables, "BODY901_PM"))

    def test_t08_retrograde_rotation_stays_negative(self):
        _, bodies = self.export()
        self.assertEqual(bodies["zedstar"]["rotation"]["period_hours"], 24.0)
        self.assertEqual(bodies["zedplanet"]["rotation"]["period_hours"], -48.0)


if __name__ == "__main__":
    unittest.main()
