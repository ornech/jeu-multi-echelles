"""Produit les surfaces génériques de la carte du système, ou vérifie les images conservées.

Spécification : `specs/noyau/carte-textures.md`, section 3.4. Outil de développement : ni le noyau ni le serveur ne le
lancent. Les familles, leurs teintes et leurs cratères sont des réglages d'affichage lus dans `textures.json` de la
carte. Une production à la taille par défaut demande environ une minute.

    python3 tools/build_generic_textures.py
    python3 tools/build_generic_textures.py --check
"""

import argparse
import hashlib
import json
import math
import random
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOG = ROOT / "tools" / "system_map" / "textures.json"
SIGNATURE = b"\x89PNG\r\n\x1a\n"
# Frequency and weight of the layers of the tint variations.
LAYERS = ((1.7, 0.40), (3.9, 0.27), (8.3, 0.17), (17.7, 0.10), (37.1, 0.06))
# Angular radius of the craters, in radians.
SMALLEST, LARGEST = 0.012, 0.32
# A rim reaches this many radii from the centre of its crater.
RIM_REACH = 1.35


class Noise:
    """Value noise of space: sampled on the sphere, it has no seam and no pinched pole."""

    def __init__(self, draw):
        table = list(range(256))
        for index in range(255, 0, -1):
            other = int(draw.random() * (index + 1))
            table[index], table[other] = table[other], table[index]
        self.table = table + table

    def at(self, x, y, z):
        table = self.table
        left, low, near = math.floor(x), math.floor(y), math.floor(z)
        x, y, z = x - left, y - low, z - near
        x, y, z = x * x * (3 - 2 * x), y * y * (3 - 2 * y), z * z * (3 - 2 * z)
        left, low, near = left & 255, low & 255, near & 255
        found = 0.0
        for step_x, weight_x in ((0, 1 - x), (1, x)):
            column = table[left + step_x]
            for step_y, weight_y in ((0, 1 - y), (1, y)):
                row = table[column + low + step_y]
                weight = weight_x * weight_y
                found += weight * ((1 - z) * table[row + near] + z * table[row + near + 1])
        return found / 255


def surface(settings, name, width):
    """Shades from 0 to 255 of an equirectangular image, east longitude to the right."""
    draw = random.Random(hashlib.sha256(name.encode("utf-8")).digest())
    height = width // 2
    noise = Noise(draw)
    longitudes = [2 * math.pi * ((column + 0.5) / width - 0.5) for column in range(width)]
    around = [(math.cos(angle), math.sin(angle)) for angle in longitudes]
    latitudes = [math.pi * (0.5 - (row + 0.5) / height) for row in range(height)]
    shades = []
    for latitude in latitudes:
        flat, up = math.cos(latitude), math.sin(latitude)
        for cosine, sine in around:
            x, y, z = flat * cosine, flat * sine, up
            value = 0.0
            for frequency, weight in LAYERS:
                value += weight * noise.at(x * frequency, y * frequency, z * frequency)
            # The layers gather around the middle; spread them over the tints.
            shades.append(0.5 + (value - 0.5) * 1.8)
    for _ in range(settings["craters"]):
        _crater(shades, draw, settings["crater_contrast"], latitudes, around, width)
    return bytes(min(255, max(0, int(shade * 255 + 0.5))) for shade in shades)


def _crater(shades, draw, contrast, latitudes, around, width):
    """A darker floor and a brighter rim; small craters are far more frequent."""
    sine = 2 * draw.random() - 1
    longitude = 2 * math.pi * draw.random() - math.pi
    radius = SMALLEST / math.sqrt(1 - draw.random() * (1 - (SMALLEST / LARGEST) ** 2))
    strength = contrast * (0.5 + draw.random() / 2)
    latitude = math.asin(sine)
    flat = math.cos(latitude)
    centre = (flat * math.cos(longitude), flat * math.sin(longitude), sine)
    reach = radius * RIM_REACH
    height = len(latitudes)
    first = max(0, int((0.5 - (latitude + reach) / math.pi) * height))
    last = min(height - 1, int((0.5 - (latitude - reach) / math.pi) * height))
    # Every column when the crater covers a pole.
    if abs(latitude) + reach >= math.pi / 2:
        columns = range(width)
    else:
        half = int(math.asin(min(1.0, math.sin(reach) / flat)) / (2 * math.pi) * width) + 1
        middle = int((longitude / (2 * math.pi) + 0.5) * width)
        columns = [column % width for column in range(middle - half, middle + half + 1)]
    for row in range(first, last + 1):
        level, up = math.cos(latitudes[row]), math.sin(latitudes[row])
        for column in columns:
            cosine, sine = around[column]
            along = level * (cosine * centre[0] + sine * centre[1]) + up * centre[2]
            distance = math.acos(max(-1.0, min(1.0, along))) / radius
            if distance >= RIM_REACH:
                continue
            change = math.exp(-(((distance - 1) / 0.13) ** 2)) * 0.8
            if distance < 1:
                change -= (1 - distance ** 2) * 0.6
            shades[row * width + column] += strength * change


def palette(tints):
    """256 colours from the darker tint to the lighter one."""
    dark, light = (bytes.fromhex(tint.lstrip("#")) for tint in tints)
    return bytes(
        (dark[channel] * (255 - shade) + light[channel] * shade + 127) // 255
        for shade in range(256)
        for channel in range(3)
    )


def write_png(path, width, height, colours, pixels):
    """A palette PNG, each row filtered by difference with the pixel on the left."""
    rows = bytearray()
    for start in range(0, width * height, width):
        row = pixels[start:start + width]
        rows.append(1)
        rows.append(row[0])
        rows.extend((row[index] - row[index - 1]) & 255 for index in range(1, width))
    content = SIGNATURE
    for kind, data in (
        (b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 3, 0, 0, 0)),
        (b"PLTE", colours),
        (b"IDAT", zlib.compress(bytes(rows), 9)),
        (b"IEND", b""),
    ):
        content += struct.pack(">I", len(data)) + kind + data
        content += struct.pack(">I", zlib.crc32(kind + data))
    path.write_bytes(content)


def read_png(path):
    """(width, height, palette, pixels) of an image this tool wrote."""
    content = path.read_bytes()
    chunks = {}
    at = len(SIGNATURE)
    while at < len(content):
        length = struct.unpack(">I", content[at:at + 4])[0]
        chunks[content[at + 4:at + 8]] = content[at + 8:at + 8 + length]
        at += length + 12
    width, height = struct.unpack(">II", chunks[b"IHDR"][:8])
    rows = zlib.decompress(chunks[b"IDAT"])
    pixels = bytearray()
    for start in range(0, height * (width + 1), width + 1):
        value = 0
        for difference in rows[start + 1:start + width + 1]:
            value = (value + difference) & 255
            pixels.append(value)
    return width, height, chunks[b"PLTE"], bytes(pixels)


def main(arguments=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="compare without writing")
    parser.add_argument("--width", type=int, default=1024)
    parser.add_argument("--out", type=Path, help="directory of the images")
    options = parser.parse_args(arguments)
    generic = json.loads(CATALOG.read_text(encoding="utf-8"))["generic"]
    out = options.out or CATALOG.parent / generic["directory"]
    if not options.check:
        out.mkdir(parents=True, exist_ok=True)
    different = []
    for family, settings in generic["families"].items():
        for variant in range(generic["variants"]):
            name = f"{family}_{variant}"
            path = out / f"{name}.png"
            image = (
                options.width,
                options.width // 2,
                palette(settings["tints"]),
                surface(settings, name, options.width),
            )
            if not options.check:
                write_png(path, *image)
            elif not path.is_file() or read_png(path) != image:
                different.append(path.name)
    if different:
        print("Images absentes ou différentes : " + ", ".join(different))
        return 1
    print(("Images conformes dans " if options.check else "Images écrites dans ") + str(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
