"""Acceptance tests AST-T01 to AST-T17 of specs/noyau/import-astronomique.md.

Every body and value below is deliberately fictitious.
"""

import collections
import contextlib
import copy
import datetime
import hashlib
import io
import json
import math
import mmap
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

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
BODY900_POLE_RA  = ( 286.125  -0.5  0. )
BODY900_POLE_DEC = (  6.3870D1 )
BODY900_NUT_PREC_PM = ( 0.  0.25 )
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


# A segment given by its stored numbers (type 17 holds twelve of them).
Raw = collections.namedtuple("Raw", "start end values")


def spk_bytes(segments, comments=(), kind=2, frame=1):
    """A little-endian SPK file.

    segments are (target, center, content[, kind]); content is a Raw, or Chebyshev records
    (mid, radius, *sets) holding 3 coefficient sets (type 2) or 6 (type 3).
    """
    comment = ("\0".join(comments) + "\0\x04").encode("latin-1")
    comment_records = [comment[at:at + 1000].ljust(1024, b" ")
                       for at in range(0, len(comment), 1000)]
    summary_record = 2 + len(comment_records)
    address = (summary_record + 1) * 1024 // 8 + 1
    summaries, data = b"", b""
    for target, center, content, *own in segments:
        if isinstance(content, Raw):
            start, end, values = content
        else:
            size = 2 + sum(len(s) for s in content[0][2:])
            values = []
            for mid, radius, *sets in content:
                values += [mid, radius] + [c for s in sets for c in s]
            start = content[0][0] - content[0][1]
            end = content[-1][0] + content[-1][1]
            values += [start, 2 * content[0][1], size, len(content)]
        summaries += struct.pack("<dd6i", start, end, target, center, frame,
                                 own[0] if own else kind, address, address + len(values) - 1)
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
            "petits_corps": {
                "centre": "zedstar", "classes_de_comete": ["ZCM"], "ecartes": [],
                "fichiers": [{"source": "rocks", "type": "asteroid"}],
            },
            "corps": [
                {"id": "zedstar", "type": "star", "physical_code": 900, "mass": ["orbits", "GM9"]},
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
        for options, date in (({"kind": 9}, 0.0), ({"frame": 17}, 0.0), ({}, 11.0)):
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
                               lambda f: f.entry["petits_corps"]["fichiers"][0].update(source="ghost")),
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


# AST-T09
class Orientation(ImportCase):
    # TX-T01
    def test_tx_t01_pole_and_meridian_are_exported_as_published(self):
        _, bodies = self.export()
        rotation = bodies["zedstar"]["rotation"]
        self.assertEqual(rotation["pole_ra_deg"], [286.125, -0.5, 0.0])
        self.assertEqual(rotation["pole_dec_deg"], [63.87, 0.0, 0.0])
        self.assertEqual(rotation["meridian_deg"], [10.0, 360.0, 0.0])
        self.assertEqual(rotation["period_hours"], 24.0)

    def test_tx_t01_nothing_is_added_when_a_variable_is_missing(self):
        _, bodies = self.export()
        # Code 909 has a meridian and no pole.
        self.assertEqual(set(bodies["zedplanet"]["rotation"]), {"period_hours", "source"})
        for missing in (b"POLE_RA", b"POLE_DEC"):
            with self.subTest(missing=missing):
                self.fixture.contents["physics"] = TEXT_KERNEL.encode("latin-1").replace(
                    b"BODY900_" + missing + b" ", b"BODY900_OTHER ")
                self.fixture.prepare()
                _, bodies = self.export()
                self.assertEqual(set(bodies["zedstar"]["rotation"]), {"period_hours", "source"})

    def test_tx_t01_more_than_three_coefficients_are_refused(self):
        self.fixture.contents["physics"] = TEXT_KERNEL.encode("latin-1").replace(
            b"( 286.125  -0.5  0. )", b"( 286.125  -0.5  0.  1. )")
        self.fixture.prepare()
        self.assert_refused("BODY900_POLE_RA")

    def test_tx_t01_ignored_periodic_terms_name_the_bodies(self):
        self.fixture.entry["provisoire"].append(
            {"id": "zed_periodic", "remplace_par": "zed", "concerne": "periodic_rotation"})
        document, _ = self.export()
        self.assertEqual(document["provisoire"][-1]["concerne"], ["zedstar"])


class Type3(unittest.TestCase):
    def test_t09_position_and_velocity_come_from_their_own_coefficients(self):
        # At s = 0.5: x = 1 + 2 s = 2 and vx = 7 + 4 s = 9 (not the slope of x).
        record = (10.0, 10.0, [1.0, 2.0], [3.0, 0.0], [0.0, 4.0],
                  [7.0, 4.0], [0.0, 2.0], [5.0, 0.0])
        file = spk.SpkFile(spk_bytes([(9, 0, [record])], kind=3), "zed.bsp")
        position, velocity = file.relative_state(9, 0, 15.0)
        self.assertEqual(position, [2.0, 3.0, 2.0])
        self.assertEqual(velocity, [9.0, 1.0, 5.0])


def precessing(a=1000.0, h=0.0, k=0.0, longitude=0.0, p=0.0, q=0.0, apsides=0.0,
               motion=0.001, node=0.0, ra=1.5 * math.pi, dec=0.5 * math.pi, center=0):
    """A type 17 file for body 9; the default pole makes the reference frame J2000."""
    values = [0.0, a, h, k, longitude, p, q, apsides, motion, node, ra, dec]
    content = Raw(-1.0e6, 1.0e6, values)
    return spk.SpkFile(spk_bytes([(9, center, content)], kind=17), "zed.bsp")


# AST-T10
class Type17(unittest.TestCase):
    def check(self, file, et, position, velocity=None, center=0):
        found_position, found_velocity = file.relative_state(9, center, et)
        for found, expected in zip(found_position, position):
            self.assertAlmostEqual(found, expected, delta=1e-6)
        if velocity is not None:
            for found, expected in zip(found_velocity, velocity):
                self.assertAlmostEqual(found, expected, delta=1e-9)

    def test_t10_circle(self):
        file = precessing()
        self.check(file, 0.0, [1000.0, 0.0, 0.0], [0.0, 1.0, 0.0])
        self.check(file, 500.0 * math.pi, [0.0, 1000.0, 0.0], [-1.0, 0.0, 0.0])

    def test_t10_ellipse(self):
        # e = 0.5 at periapsis: r = 500, speed = n a sqrt((1 + e) / (1 - e)).
        self.check(precessing(k=0.5), 0.0, [500.0, 0.0, 0.0], [0.0, math.sqrt(3.0), 0.0])

    def test_t10_apsidal_precession(self):
        file = precessing(k=0.5, apsides=0.0004)
        speed = 0.6 * math.sqrt(3.0) + 0.0004 * 500.0
        self.check(file, 0.0, [500.0, 0.0, 0.0], [0.0, speed, 0.0])
        # One anomalistic turn later the periapsis has turned by 240 degrees.
        angle = math.radians(240.0)
        self.check(file, 2.0 * math.pi / 0.0006,
                   [500.0 * math.cos(angle), 500.0 * math.sin(angle), 0.0],
                   [-speed * math.sin(angle), speed * math.cos(angle), 0.0])

    def test_t10_inclined_pole(self):
        self.check(precessing(ra=0.0, dec=0.0), 0.0, [0.0, 1000.0, 0.0], [0.0, 0.0, 1.0])

    def test_t10_nodal_precession(self):
        # Inclination 90 degrees: after a quarter turn of the node the argument of
        # latitude (n - node rate) t is three quarters of a turn.
        file = precessing(q=1.0, node=0.00025)
        self.check(file, 0.5 * math.pi / 0.00025, [0.0, 0.0, -1000.0])

    def test_t10_velocity_is_the_derivative_of_the_position(self):
        file = precessing(h=0.2, k=0.3, longitude=1.0, p=0.4, q=-0.3, apsides=0.0002,
                          node=-0.00015, ra=0.7, dec=1.1)
        step = 0.01
        for et in (0.0, 1234.0, -5678.0):
            _, velocity = file.relative_state(9, 0, et)
            before, _ = file.relative_state(9, 0, et - step)
            after, _ = file.relative_state(9, 0, et + step)
            for found, low, high in zip(velocity, before, after):
                self.assertAlmostEqual(found, (high - low) / (2 * step), delta=1e-7)

    def test_t10_center_equal_to_the_planet_needs_no_other_segment(self):
        self.check(precessing(center=900), 0.0, [1000.0, 0.0, 0.0], center=900)

    def test_t10_open_ellipse_is_refused(self):
        with self.assertRaisesRegex(AstroError, "zed.bsp"):
            precessing(h=0.8, k=0.7).relative_state(9, 0, 0.0)


TABLE = [
    "     Zedplanet   9     7.0000000000000D+04   16     15    ZEDMODEL",
    "     S3000_z_4   911   2.0000000000000E+04    1      8    ZEDMODEL",
    "     Zedmute     912   0.0000000000000E+00    1      8    ZEDMODEL",
    "     Zedwrnog    913   0.0000000000000E+00    1      8    ZEDMODEL",
    "     S3000_z_4   911   9.0000000000000E+04    1      8    ZEDMODEL",
]


class SatelliteCase(ImportCase):
    """A planet of own mass 70000 (code 9) with a group of moons in a second file."""

    def setUp(self):
        super().setUp()
        speed = {code: circle(5.0e3, gm)
                 for code, gm in ((911, 9.0e4), (912, 7.0e4), (913, 7.0e4))}
        moons = [(code, 9, records) for code, records in speed.items()]
        moons.append((914, 9, circle(5.0e3, 7.0e4)))
        # As in the real files, the moons and the planet are given about the barycentre.
        at_centre = [(EPOCH_ET, 1000.0, [0.0, 0.0], [0.0, 0.0], [0.0, 0.0])]
        self.fixture.contents["moons.bsp"] = spk_bytes(
            [(9, 900, circle(1.0e6, GM)), (909, 9, at_centre)] + moons, TABLE
        )
        planet = self.fixture.entry["corps"][1]
        planet["mass"] = ["moons.bsp", "9"]
        self.group = {"fichier": "moons.bsp", "centre": "zedplanet",
                      "codes": [911, 912, 913, 914],
                      "noms": {"913": "Zedwrong", "914": "S/3000 Z 9"}}
        self.fixture.entry["satellites"] = [self.group]
        self.fixture.entry["provisoire"].append({
            "id": "zed_mass", "remplace_par": "zed", "concerne": "satellites_without_mass",
        })
        self.fixture.prepare()


# AST-T11 AST-T12
class Satellites(SatelliteCase):
    def test_t11_tables_give_names_and_masses_and_the_first_row_wins(self):
        _, bodies = self.export()
        self.assertEqual(bodies["sat-911"]["gm"], {"km3_s2": 20000.0, "source": "moons.bsp"})
        self.assertNotIn("gm", bodies["sat-912"])
        self.assertNotIn("gm", bodies["sat-914"])
        # The orbit of 911 uses planet 70000 plus its own 20000; 912 the planet alone.
        for body_id in ("sat-911", "sat-912"):
            self.assertAlmostEqual(bodies[body_id]["orbit"]["a_km"], 5.0e3, delta=1e-6)
            self.assertAlmostEqual(bodies[body_id]["orbit"]["e"], 0.0, delta=1e-9)

    def test_t11_moons_without_mass_are_listed(self):
        document, _ = self.export()
        listed = {p["id"]: p["concerne"] for p in document["provisoire"]}
        self.assertEqual(listed["zed_mass"], ["sat-912", "sat-913", "sat-914"])

    def test_t12_each_code_gives_a_named_satellite(self):
        _, bodies = self.export()
        found = {i: b["name"] for i, b in bodies.items() if i.startswith("sat-")}
        self.assertEqual(found, {"sat-911": "S/3000 Z 4", "sat-912": "Zedmute",
                                 "sat-913": "Zedwrong", "sat-914": "S/3000 Z 9"})
        self.assertEqual(bodies["sat-911"]["type"], "satellite")
        self.assertEqual(bodies["sat-911"]["centre"], "zedplanet")
        self.assertEqual(bodies["sat-911"]["orbit"]["source"], "moons.bsp")

    def test_t12_provisional_designations_take_their_usual_form(self):
        for raw, expected in (("S2011_j4", "S/2011 J 4"), ("S2004_s54", "S/2004 S 54"),
                              ("S/2009_s_2", "S/2009 S 2"), ("S2025_u1", "S/2025 U 1"),
                              ("S2004_s07", "S/2004 S 7"),
                              ("Himalia", "Himalia"), ("S2011", "S2011")):
            self.assertEqual(astro.usual_name(raw), expected)

    def test_t12_absent_repeated_or_unnamed_code_is_refused(self):
        cases = {
            "body code 999 absent": lambda g: g["codes"].append(999),
            "sat-911: identifier used twice": lambda g: g["codes"].append(911),
            "sat-914: missing name": lambda g: g["noms"].pop("914"),
            "unknown central body": lambda g: g.update(centre="ghost"),
            "zedstar: missing field physical_code": lambda g: None,
        }
        for expected, change in cases.items():
            with self.subTest(expected):
                saved = copy.deepcopy(self.fixture.entry)
                group = self.fixture.entry["satellites"][0]
                change(group)
                if expected.startswith("zedstar"):
                    group.update(centre="zedstar")
                    del self.fixture.entry["corps"][0]["physical_code"]
                self.assert_refused(expected)
                self.fixture.entry = saved


# AST-T13
class SmallBodies(ImportCase):
    def setUp(self):
        super().setUp()
        rocks = self.fixture.contents["rocks"]
        rocks["fields"] = rocks["fields"] + ["class", "GM"]
        rocks["data"] = [row + extra for row, extra in
                         zip(rocks["data"], (["ZAB", "0.5"], ["ZCM", None]))]
        far = copy.deepcopy(rocks)
        far["data"][0][0], far["data"][1][0] = 8001, 8002
        far["data"][1][16] = "ZAB"
        self.fixture.contents["far"] = far
        small = self.fixture.entry["petits_corps"]
        small["fichiers"].append({"source": "far", "type": "jupiter_trojan"})
        small["ecartes"] = [8002]
        self.fixture.prepare()

    def test_t13_type_comes_from_the_file_or_the_comet_class(self):
        _, bodies = self.export()
        found = {i: b["type"] for i, b in bodies.items() if "-" in i}
        self.assertEqual(found, {"ast-7001": "asteroid", "com-7002": "comet",
                                 "ast-8001": "jupiter_trojan"})

    def test_t13_excluded_identifier_is_not_taken(self):
        _, bodies = self.export()
        self.assertNotIn("ast-8002", bodies)

    def test_t13_a_named_small_body_takes_its_name(self):
        self.fixture.entry["petits_corps"]["noms"] = {"8001": "zedrock"}
        self.fixture.prepare()
        _, bodies = self.export()
        self.assertEqual(bodies["zedrock"]["type"], "jupiter_trojan")
        self.assertNotIn("ast-8001", bodies)

    # AST-T14
    def test_t14_exported_mass_is_the_body_alone(self):
        document, bodies = self.export()
        self.assertEqual(document["version_format"], 4)
        self.assertEqual(bodies["ast-7001"]["gm"], {"km3_s2": 0.5, "source": "rocks"})
        self.assertNotIn("gm", bodies["com-7002"])
        self.assertEqual(bodies["zedstar"]["gm"], {"km3_s2": 60000.0, "source": "orbits"})
        # The planet's orbit uses two parameters; no mass is declared for the planet.
        self.assertNotIn("gm", bodies["zedplanet"])

    def test_t14_declared_mass_absent_from_the_file_is_refused(self):
        self.fixture.entry["corps"][0]["mass"] = ["orbits", "955"]
        self.assert_refused("955")


# AST-T17
class EstimatedSizes(ImportCase):
    """Rows 7001 (diameter 50) and 7002 (no diameter) with a magnitude column."""

    def setUp(self):
        super().setUp()
        rocks = self.fixture.contents["rocks"]
        rocks["fields"] = rocks["fields"] + ["H", "class"]
        rocks["data"] = [row + ["5.0", "ZAB"] for row in rocks["data"]]
        self.fixture.entry["petits_corps"]["fichiers"][0]["taille_estimee"] = True
        self.fixture.entry["estimation"] = {
            "constante_km": 1000, "seuil_h": 2, "albedo_brillant": [0.25, 0.25],
            "albedo_autre": [0.01, 0.01], "cle_de_tirage": "zed",
            "statut": "DÉCISION DE CONCEPTION",
        }
        self.fixture.entry["provisoire"].append(
            {"id": "zed_estimate", "remplace_par": "zed", "concerne": "estimated_sizes"}
        )
        self.fixture.prepare()

    def size_of(self, magnitude):
        self.fixture.contents["rocks"]["data"][1][16] = magnitude
        self.fixture.prepare()
        return self.export()[1]["ast-7002"].get("size")

    def test_t17_the_range_follows_the_magnitude_threshold_included(self):
        # 1000 / sqrt(albedo) * 10^(-H/5), halved.
        for magnitude, albedo, radius in (
            ("0", 0.25, 1000.0), ("5", 0.01, 500.0), ("2", 0.01, 1990.53585277),
        ):
            with self.subTest(magnitude):
                self.assertEqual(self.size_of(magnitude), {
                    "mean_radius_km": radius, "statut": "DÉCISION DE CONCEPTION",
                    "estimated_from": {"h": float(magnitude), "albedo": albedo},
                })

    def test_t17_the_draw_of_a_body_is_fixed_by_the_key(self):
        self.fixture.entry["estimation"]["albedo_autre"] = [0.1, 0.5]
        size = self.size_of("5")
        # SHA-256 of "zed:ast-7002" gives u = 0.938726805278744.
        self.assertEqual(size["estimated_from"]["albedo"], 0.475490722111)
        self.assertEqual(size["mean_radius_km"], 72.5101795761)
        self.assertEqual(self.size_of("5"), size)
        self.fixture.entry["estimation"]["cle_de_tirage"] = "other"
        self.assertNotEqual(self.size_of("5"), size)

    def test_t17_only_a_missing_diameter_is_estimated_and_listed(self):
        document, bodies = self.export()
        self.assertEqual(bodies["ast-7001"]["size"],
                         {"mean_radius_km": 25.0, "source": "rocks"})
        self.assertNotIn("composition", bodies["ast-7002"])
        listed = {p["id"]: p["concerne"] for p in document["provisoire"]}
        self.assertEqual(listed["zed_estimate"], ["ast-7002"])

    def test_t17_no_magnitude_no_comet_and_no_other_family(self):
        self.assertIsNone(self.size_of(None))
        self.fixture.contents["rocks"]["data"][1][17] = "ZCM"
        self.fixture.contents["rocks"]["data"][1][16] = "5"
        self.fixture.prepare()
        self.assertNotIn("size", self.export()[1]["com-7002"])
        self.fixture.contents["rocks"]["data"][1][17] = "ZAB"
        del self.fixture.entry["petits_corps"]["fichiers"][0]["taille_estimee"]
        self.fixture.prepare()
        self.assertNotIn("size", self.export()[1]["ast-7002"])

    def test_t17_incomplete_or_inconsistent_data_is_refused(self):
        cases = {
            "missing field estimation": lambda e: e.pop("estimation"),
            "missing field cle_de_tirage": lambda e: e["estimation"].pop("cle_de_tirage"),
            "unknown status": lambda e: e["estimation"].update(statut="ZED"),
            "must be positive": lambda e: e["estimation"].update(constante_km=0),
            "albedo_autre is not a range":
                lambda e: e["estimation"].update(albedo_autre=[0.2, 0.1]),
            "albedo_brillant is not a range":
                lambda e: e["estimation"].update(albedo_brillant=[0, 0.5]),
            "must hold a minimum and a maximum":
                lambda e: e["estimation"].update(albedo_brillant=[0.5]),
        }
        for expected, change in cases.items():
            with self.subTest(expected):
                saved = copy.deepcopy(self.fixture.entry)
                change(self.fixture.entry)
                self.assert_refused(expected)
                self.fixture.entry = saved


# AST-T15
class Categories(ImportCase):
    def categorise(self, *items):
        self.fixture.entry["compositions"] = list(items)
        self.fixture.entry["provisoire"].append(
            {"id": "zed_category", "remplace_par": "zed", "concerne": "categorised"}
        )

    def item(self, body_id, **changes):
        return {"id": body_id, "categorie": "icy",
                "statut": "DÉCISION DE CONCEPTION", **changes}

    def test_t15_categorised_bodies_carry_their_status_and_are_listed(self):
        self.categorise(self.item("zedplanet"), self.item("ast-7001"), self.item("ghost"))
        document, bodies = self.export()
        self.assertEqual(bodies["zedplanet"]["category"],
                         {"value": "icy", "statut": "DÉCISION DE CONCEPTION"})
        self.assertNotIn("category", bodies["zedstar"])
        self.assertNotIn("ghost", bodies)
        listed = {p["id"]: p["concerne"] for p in document["provisoire"]}
        self.assertEqual(listed["zed_category"], ["ast-7001", "zedplanet"])

    def test_t15_unknown_category_or_missing_status_is_refused(self):
        cases = {
            "unknown category": [self.item("zedplanet", categorie="wooden")],
            "missing field statut": [self.item("zedplanet", statut="")],
            "status of a category": [self.item("zedplanet", statut="RÉEL")],
            "declared twice": [self.item("zedplanet"), self.item("zedplanet")],
        }
        for expected, items in cases.items():
            with self.subTest(expected):
                saved = copy.deepcopy(self.fixture.entry)
                self.categorise(*items)
                self.assert_refused(expected)
                self.fixture.entry = saved


# AST-T16
class LargeFiles(ImportCase):
    def test_t16_orbit_files_are_mapped_and_hashed_in_parts(self):
        self.fixture.contents["big.bsp"] = self.fixture.contents.pop("orbits")
        self.fixture.entry["corps"][1]["orbit"].update(
            file="big.bsp", gm=[["big.bsp", "GM9"], ["big.bsp", "901"]])
        self.fixture.entry["corps"][0]["mass"] = ["big.bsp", "GM9"]
        self.fixture.prepare()
        read_whole = Path.read_bytes

        def guarded(path):
            self.assertNotEqual(path.suffix, ".bsp", "an orbit file was read in one block")
            return read_whole(path)

        keys = {"zedkey"}
        with mock.patch.object(Path, "read_bytes", guarded), \
                mock.patch.object(astro, "CHUNK", 7):
            files = astro.Files(self.fixture.files, self.fixture.entry["fichiers"], keys)
            self.assertIsInstance(files.spk("big.bsp").data, mmap.mmap)
            self.export()
        pinned = hashlib.sha256((self.fixture.files / "big.bsp").read_bytes()).hexdigest()
        self.assertIn(pinned, [s["sha256"] for s in files.sources])


if __name__ == "__main__":
    unittest.main()
