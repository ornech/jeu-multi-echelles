"""The grain of the grounds of the windshield (specs/noyau/carte-textures.md, 3.4)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent.parent / "tools"))

import build_ground_detail as detail  # noqa: E402


class GroundDetail(unittest.TestCase):
    def test_kept_images_are_those_of_the_tool(self):
        self.assertEqual(detail.main(["--check"]), 0)

    def test_tiles_join_and_stay_neutral(self):
        for kind in detail.KINDS:
            pixels = detail.tile(kind)
            for channel in range(3):
                values = pixels[channel::3]
                self.assertAlmostEqual(sum(values) / len(values), 128, delta=3)
            blue = pixels[2::3]
            size = detail.SIZE
            across = sum(abs(blue[row * size] - blue[row * size - 1 + size]) for row in range(size)) / size
            inside = sum(abs(blue[row * size + 1] - blue[row * size]) for row in range(size)) / size
            self.assertLess(across, inside * 2 + 2)


if __name__ == "__main__":
    unittest.main()
