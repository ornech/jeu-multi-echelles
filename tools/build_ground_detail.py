"""Produit le grain des sols du pare-brise (`client/pilot/ground_*.png`), ou vérifie les images conservées.

Spécification : `specs/noyau/carte-textures.md`, section 3.4. Outil de développement. Chaque image est un carreau sans
couture : pente vers la droite en rouge, pente vers le bas en vert (128 : plat), teinte en bleu (128 : celle de la
carte), arrondis au hasard pour que nul palier ne se voie de près. Une production demande une ou deux secondes.

    python3 tools/build_ground_detail.py
    python3 tools/build_ground_detail.py --check
"""

import argparse
import math
import random
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "client" / "pilot"
SIZE = 512
# Craters of the bare ground: how many, and their radii as shares of the tile.
CRATERS, SMALLEST, LARGEST = 1100, 0.005, 0.12
RIM_REACH = 1.6
# For each kind: the cells of the widest layer of noise, the layers, the share a layer keeps of the one
# before, whether the layers are folded into crests, the craters, the height of the noise in shares of
# the tile, the strength of the tint.
KINDS = {
    "craters": (5, 6, 0.5, False, True, 0.045, 0.50),
    "worn": (4, 7, 0.46, True, False, 0.055, 0.45),
}


def layers(draw, cells, count, kept, folded):
    """Noise from -1 to 1 whose edges join."""
    found = [0.0] * (SIZE * SIZE)
    weight, total = 1.0, 0.0
    for _ in range(count):
        nodes = [[draw.random() * 2 - 1 for _ in range(cells)] for _ in range(cells)]
        ways = []
        for index in range(SIZE):
            place = index * cells / SIZE
            low = int(place)
            step = place - low
            ways.append((low, (low + 1) % cells, step * step * step * (step * (step * 6 - 15) + 10)))
        for row, (top, bottom, down) in enumerate(ways):
            above, below = nodes[top], nodes[bottom]
            line = [a + (b - a) * down for a, b in zip(above, below)]
            for column, (left, right, across) in enumerate(ways):
                value = line[left] + (line[right] - line[left]) * across
                if folded:
                    value = 1 - 2.6 * abs(value)
                found[row * SIZE + column] += weight * value
        total += weight
        weight *= kept
        cells *= 2
    return [value / total for value in found]


def dig(draw, heights, tints):
    """Craters of every age, many small ones for a wide one: bowl, rim, and the light dust thrown around."""
    for _ in range(CRATERS):
        radius = SMALLEST / math.sqrt(1 - draw.random() * (1 - (SMALLEST / LARGEST) ** 2)) * SIZE
        fresh = 0.25 + 0.75 * draw.random() ** 2
        middle, centre = draw.random() * SIZE, draw.random() * SIZE
        reach = int(radius * RIM_REACH) + 1
        for row in range(int(middle) - reach, int(middle) + reach + 1):
            for column in range(int(centre) - reach, int(centre) + reach + 1):
                away = math.hypot(row - middle, column - centre) / radius
                if away >= RIM_REACH:
                    continue
                if away < 1:
                    height = 0.40 * away ** 2.4 - 0.31
                else:
                    height = 0.09 * ((RIM_REACH - away) / (RIM_REACH - 1)) ** 2.5
                at = row % SIZE * SIZE + column % SIZE
                heights[at] += fresh * height * radius / SIZE
                edge = max(0.0, min(1.0, (away - 0.65) / 0.35))
                tints[at] += fresh * (0.6 * edge - 0.2) * (1 - (away / RIM_REACH) ** 2)


def tile(kind):
    """The pixels of a tile, red, green, blue."""
    cells, count, kept, folded, craters, high, strength = KINDS[kind]
    draw = random.Random("ground " + kind)
    noise = layers(draw, cells, count, kept, folded)
    heights = [value * high for value in noise]
    tints = list(noise)
    if craters:
        dig(draw, heights, tints)
    mean = sum(tints) / len(tints)
    pixels = bytearray()
    for row in range(SIZE):
        up, down = (row - 1) % SIZE * SIZE, (row + 1) % SIZE * SIZE
        for column in range(SIZE):
            here = row * SIZE
            across = heights[here + (column + 1) % SIZE] - heights[here + (column - 1) % SIZE]
            along = heights[down + column] - heights[up + column]
            for value in (
                across * SIZE / 2 / 2,
                along * SIZE / 2 / 2,
                (tints[here + column] - mean) * strength,
            ):
                pixels.append(max(0, min(255, math.floor(128 + 127 * value + draw.random()))))
    return bytes(pixels)


def png(pixels):
    rows = b"".join(b"\0" + pixels[start:start + SIZE * 3] for start in range(0, len(pixels), SIZE * 3))
    content = b"\x89PNG\r\n\x1a\n"
    for name, data in (
        (b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 2, 0, 0, 0)),
        (b"IDAT", zlib.compress(rows, 9)),
        (b"IEND", b""),
    ):
        content += struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))
    return content


def pixels_of(content):
    """The pixels of an image this tool wrote."""
    start = content.index(b"IDAT")
    length = struct.unpack(">I", content[start - 4:start])[0]
    rows = zlib.decompress(content[start + 4:start + 4 + length])
    width = SIZE * 3 + 1
    return b"".join(rows[at + 1:at + width] for at in range(0, len(rows), width))


def main(arguments=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="compare without writing")
    options = parser.parse_args(arguments)
    different = []
    for kind in KINDS:
        path = OUT / f"ground_{kind}.png"
        pixels = tile(kind)
        if not options.check:
            path.write_bytes(png(pixels))
        elif not path.is_file() or pixels_of(path.read_bytes()) != pixels:
            different.append(path.name)
    if different:
        print("Images absentes ou différentes : " + ", ".join(different))
        return 1
    print(("Images conformes dans " if options.check else "Images écrites dans ") + str(OUT))
    return 0


if __name__ == "__main__":
    sys.exit(main())
