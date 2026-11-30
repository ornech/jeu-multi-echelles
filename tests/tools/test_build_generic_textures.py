"""TX-T07 of specs/noyau/carte-textures.md: the generic surfaces of the system map."""

import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(REPO / "tools"))

import build_generic_textures  # noqa: E402

WIDTH = 64


def run(*arguments):
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        code = build_generic_textures.main(list(arguments))
    return code, output.getvalue()


class GenericTextures(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.directory = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.directory.cleanup)
        cls.root = Path(cls.directory.name)
        cls.out = cls.root / "first"
        code, output = run("--width", str(WIDTH), "--out", str(cls.out))
        assert code == 0, output
        catalog = json.loads(build_generic_textures.CATALOG.read_text(encoding="utf-8"))
        cls.generic = catalog["generic"]
        cls.names = [
            f"{family}_{variant}.png"
            for family in cls.generic["families"]
            for variant in range(cls.generic["variants"])
        ]

    def test_every_family_has_its_variants_and_they_differ(self):
        self.assertEqual(sorted(path.name for path in self.out.iterdir()), sorted(self.names))
        images = {build_generic_textures.read_png(self.out / name) for name in self.names}
        self.assertEqual(len(images), len(self.names))
        for width, height, palette, pixels in images:
            self.assertEqual((width, height), (WIDTH, WIDTH // 2))
            self.assertEqual((len(palette), len(pixels)), (768, width * height))

    def test_the_same_pixels_are_made_again(self):
        again = self.root / "again"
        self.assertEqual(run("--width", str(WIDTH), "--out", str(again))[0], 0)
        for name in self.names:
            self.assertEqual(
                build_generic_textures.read_png(again / name),
                build_generic_textures.read_png(self.out / name),
                name,
            )

    def test_the_left_and_right_edges_join(self):
        for name in self.names:
            width, height, _, pixels = build_generic_textures.read_png(self.out / name)
            rows = [pixels[row * width:(row + 1) * width] for row in range(height)]
            across = sum(abs(row[0] - row[-1]) for row in rows) / height
            inside = sum(
                abs(row[column] - row[column + 1]) for row in rows for column in range(width - 1)
            ) / (height * (width - 1))
            self.assertLess(across, 1.5 * inside, name)

    def test_the_check_passes_then_fails_on_a_changed_or_missing_image(self):
        arguments = ("--width", str(WIDTH), "--out", str(self.out), "--check")
        code, output = run(*arguments)
        self.assertEqual(code, 0, output)
        path = self.out / self.names[0]
        original = path.read_bytes()
        self.addCleanup(path.write_bytes, original)
        width, height, palette, pixels = build_generic_textures.read_png(path)
        changed = bytes([pixels[0] ^ 1]) + pixels[1:]
        build_generic_textures.write_png(path, width, height, palette, changed)
        code, output = run(*arguments)
        self.assertEqual(code, 1)
        self.assertIn(self.names[0], output)
        path.unlink()
        self.assertEqual(run(*arguments)[0], 1)


if __name__ == "__main__":
    unittest.main()
