#!/usr/bin/env python3
"""Draw the surfaces of vessels, stations and bases (specs/noyau/vue-pilote.md, 3.5).

Every image is drawn here from a seed: nothing comes from elsewhere. Two images come out, each a
column of square layers that repeat without a seam:
  client/pilot/structure_tone.png   red the tone of the paint, green the bare metal, blue what shines
                                    from inside, alpha the roughness;
  client/pilot/structure_shape.png  red and green the slope, blue the depth of the hollows.

    python3 tools/build_structure_textures.py
"""

from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 1024
OUT = Path(__file__).resolve().parent.parent / "client" / "pilot"


class Layer:
    """A square surface: its height in pixels, its tone, and what it is made of."""

    def __init__(self, seed: int) -> None:
        self.random = np.random.default_rng(seed)
        self.height = np.zeros((SIZE, SIZE), np.float32)
        self.tone = np.full((SIZE, SIZE), 0.8, np.float32)
        self.metal = np.zeros((SIZE, SIZE), np.float32)
        self.light = np.zeros((SIZE, SIZE), np.float32)
        self.rough = np.full((SIZE, SIZE), 0.62, np.float32)

    def part(self, x: int, y: int, wide: int, high: int):
        """The pixels of a rectangle, across the edges of the image when it must."""
        return np.ix_(np.arange(y, y + high) % SIZE, np.arange(x, x + wide) % SIZE)

    def box(self, x: int, y: int, wide: int, high: int, rise: float, tone: float | None = None,
            bevel: int = 2) -> None:
        """A raised (or sunk) block with bevelled sides."""
        if wide < 2 or high < 2:
            return
        where = self.part(x, y, wide, high)
        across = np.minimum(np.arange(wide), np.arange(wide)[::-1]) + 1
        down = np.minimum(np.arange(high), np.arange(high)[::-1]) + 1
        edge = np.minimum(np.minimum.outer(down, across) / (bevel + 1), 1.0)
        self.height[where] += (rise * edge).astype(np.float32)
        if tone is not None:
            self.tone[where] = tone

    def pipe(self, x: int, y: int, length: int, wide: int, rise: float, tone: float,
             upright: bool) -> None:
        """A round pipe and its collars."""
        across = np.sqrt(np.maximum(1.0 - np.linspace(-1, 1, wide) ** 2, 0.0)) * rise
        bar = np.repeat(across[:, None], length, axis=1)
        collars = (np.arange(length) % 64) < 6
        bar[:, collars] += 1.5
        shade = np.full(bar.shape, tone, np.float32)
        shade[:, collars] *= 1.25
        if upright:
            bar, shade = bar.T, shade.T
        where = self.part(x, y, bar.shape[1], bar.shape[0])
        self.height[where] = np.maximum(self.height[where], bar)
        self.tone[where] = shade
        self.metal[where] = 0.6

    def disc(self, x: int, y: int, radius: int, rise: float, tone: float, rings: int = 0) -> None:
        span = np.arange(-radius, radius + 1)
        away = np.hypot(*np.meshgrid(span, span))
        where = self.part(x - radius, y - radius, 2 * radius + 1, 2 * radius + 1)
        inside = away <= radius
        bump = np.clip((radius - away) / 2.0, 0, 1) * rise
        for ring in range(rings):
            bump += (np.abs(away - radius * (ring + 1) / (rings + 1)) < 1.5) * -rise * 0.6
        self.height[where] += np.where(inside, bump, 0).astype(np.float32)
        self.tone[where] = np.where(inside, tone, self.tone[where])

    def slats(self, x: int, y: int, wide: int, high: int, pitch: int, depth: float = 5.0) -> None:
        """A grille: slats that lean, over the dark."""
        where = self.part(x, y, wide, high)
        phase = (np.arange(high) % pitch) / pitch
        self.height[where] += np.repeat((phase * depth - depth)[:, None], wide, axis=1).astype(np.float32)
        self.tone[where] = np.repeat((0.18 + 0.4 * phase)[:, None], wide, axis=1).astype(np.float32)
        self.metal[where] = 0.4


def noise(random: np.random.Generator, cells_x: int, cells_y: int) -> np.ndarray:
    """A smooth noise that repeats, from 0 to 1."""
    grid = random.random((cells_y, cells_x)).astype(np.float32)
    ys = np.arange(SIZE) * cells_y / SIZE
    xs = np.arange(SIZE) * cells_x / SIZE
    y0, x0 = ys.astype(int), xs.astype(int)
    ty, tx = ys - y0, xs - x0
    ty, tx = (ty * ty * (3 - 2 * ty))[:, None], (tx * tx * (3 - 2 * tx))[None, :]
    y1, x1 = (y0 + 1) % cells_y, (x0 + 1) % cells_x
    top = grid[np.ix_(y0, x0)] * (1 - tx) + grid[np.ix_(y0, x1)] * tx
    low = grid[np.ix_(y1, x0)] * (1 - tx) + grid[np.ix_(y1, x1)] * tx
    return (top * (1 - ty) + low * ty).astype(np.float32)


def cloud(random: np.random.Generator, cells: int, octaves: int = 4) -> np.ndarray:
    total, weight = np.zeros((SIZE, SIZE), np.float32), 0.0
    for octave in range(octaves):
        share = 0.55 ** octave
        total += share * noise(random, cells * 2 ** octave, cells * 2 ** octave)
        weight += share
    return total / weight


def cut(random: np.random.Generator, x: int, y: int, wide: int, high: int, least: int,
        grid: int) -> list[tuple[int, int, int, int]]:
    """A rectangle cut again and again, on a grid."""
    can_x, can_y = wide >= 2 * least, high >= 2 * least
    if not can_x and not can_y or max(wide, high) < least * 5 and random.random() < 0.22:
        return [(x, y, wide, high)]
    lengthways = can_x and (not can_y or wide * random.uniform(0.7, 1.4) > high)
    whole = wide if lengthways else high
    at = int(random.integers(least // grid, (whole - least) // grid + 1)) * grid
    if lengthways:
        return cut(random, x, y, at, high, least, grid) + cut(random, x + at, y, wide - at, high, least, grid)
    return cut(random, x, y, wide, at, least, grid) + cut(random, x, y + at, wide, high - at, least, grid)


def wear(layer: Layer, streaks: float, chips: float) -> None:
    """Dirt that runs down, paint gone from the edges, stains."""
    random = layer.random
    run = noise(random, 170, 5) * noise(random, 60, 9)
    layer.tone *= 1.0 - streaks * np.clip(run * 1.9 - 0.35, 0, 1)
    layer.tone *= 0.84 + 0.30 * cloud(random, 4)
    rising = np.roll(layer.height, 2, 0) + np.roll(layer.height, -2, 0) \
        + np.roll(layer.height, 2, 1) + np.roll(layer.height, -2, 1) - 4 * layer.height
    worn = np.clip(-rising / 5.0, 0, 1) * (cloud(random, 24, 3) > 0.56) * chips
    layer.metal = np.maximum(layer.metal, worn)
    layer.tone = layer.tone * (1 - worn) + 0.95 * worn
    layer.tone *= 1.0 - 0.45 * np.clip(rising / 7.0, 0, 1)
    layer.rough += 0.22 * (cloud(random, 8) - 0.5) - 0.2 * layer.metal


def rivets(layer: Layer, x: int, y: int, wide: int, high: int, pitch: int) -> None:
    for along in range(x + 7, x + wide - 6, pitch):
        for up in (y + 7, y + high - 8):
            layer.box(along, up, 3, 3, 1.4, None, 1)
    for up in range(y + 7 + pitch, y + high - 8 - pitch // 2, pitch):
        for along in (x + 7, x + wide - 8):
            layer.box(along, up, 3, 3, 1.4, None, 1)


def plates(layer: Layer, least: int, spread: float) -> None:
    """Armour in plates of several thicknesses, a few of them of another paint."""
    random = layer.random
    for x, y, wide, high in cut(random, 0, 0, SIZE, SIZE, least, 16):
        tone = float(np.clip(random.normal(0.8, spread), 0.5, 1.0))
        if random.random() < 0.07:
            tone *= 0.55
        layer.box(x + 1, y + 1, wide - 2, high - 2, 4.0 + 2.0 * random.integers(0, 3), tone, 2)
        dice = random.random()
        if dice < 0.45:
            rivets(layer, x, y, wide, high, 16)
        if wide > 90 and high > 60 and dice < 0.5:
            at_x = x + int(random.integers(14, wide - 74))
            at_y = y + int(random.integers(12, high - 46))
            kind = random.integers(0, 5)
            if kind == 0:
                layer.slats(at_x, at_y, 60, 32, 8)
            elif kind == 1:
                layer.box(at_x, at_y, 44, 34, 3.0, tone * 0.9)
                layer.box(at_x + 16, at_y + 13, 12, 5, 3.0, 0.4)
            elif kind == 2:
                layer.disc(at_x + 18, at_y + 18, 16, 3.0, tone * 0.85, 1)
            elif kind == 3:
                # A stencil: short dark dashes.
                for line in range(3):
                    layer.tone[layer.part(at_x, at_y + line * 8, int(random.integers(16, 58)), 4)] = 0.32
            else:
                layer.box(at_x, at_y, 58, 30, -5.0, 0.36)
                for bar in range(3):
                    layer.pipe(at_x + 3, at_y + 4 + bar * 8, 52, 6, 5.0, 0.55, False)


def plating() -> Layer:
    layer = Layer(11)
    plates(layer, 48, 0.06)
    wear(layer, 0.35, 0.8)
    return layer


def machinery() -> Layer:
    """What the plates hide: boxes, pipes, grilles and domes, one over the other."""
    layer = Layer(23)
    random = layer.random
    layer.tone[:] = 0.34
    for x, y, wide, high in cut(random, 0, 0, SIZE, SIZE, 32, 16):
        kind, tone = random.random(), float(random.uniform(0.38, 0.82))
        if kind < 0.42:
            rise = float(random.uniform(3, 15))
            layer.box(x + 3, y + 3, wide - 6, high - 6, rise, tone, 3)
            for _ in range(int(wide * high / 2600)):
                w, h = int(random.integers(8, max(wide // 2, 9))), int(random.integers(6, max(high // 2, 7)))
                layer.box(x + int(random.integers(3, max(wide - w - 2, 4))),
                          y + int(random.integers(3, max(high - h - 2, 4))), w, h,
                          float(random.uniform(2, 6)), float(np.clip(tone * random.uniform(0.7, 1.25), 0, 1)))
        elif kind < 0.66:
            upright = high > wide
            room, length = (wide, high) if upright else (high, wide)
            count = max(room // 14, 1)
            step = room // count
            for one in range(count):
                if upright:
                    layer.pipe(x + one * step + 1, y, length, step - 3, step * 0.5, tone, True)
                else:
                    layer.pipe(x, y + one * step + 1, length, step - 3, step * 0.5, tone, False)
        elif kind < 0.82:
            layer.slats(x + 4, y + 4, wide - 8, high - 8, 10, 7.0)
        elif min(wide, high) > 40:
            radius = min(wide, high) // 2 - 5
            layer.disc(x + wide // 2, y + high // 2, radius, 9.0, tone, 2)
            layer.disc(x + wide // 2, y + high // 2, radius // 3, 6.0, tone * 0.7)
    # Long pipes over the whole, and their light spots here and there.
    for _ in range(7):
        layer.pipe(0, int(random.integers(0, SIZE)), SIZE, int(random.integers(8, 16)), 16.0, 0.6, False)
    for _ in range(36):
        x, y = (int(v) for v in random.integers(0, SIZE, 2))
        layer.light[layer.part(x, y, 8, 4)] = 1.0
    wear(layer, 0.4, 0.7)
    return layer


def decks() -> Layer:
    """Decks one over the other, 64 pixels each, and their windows, lit by groups."""
    layer = Layer(37)
    random = layer.random
    for deck in range(16):
        top = deck * 64
        layer.box(0, top, SIZE, 7, 5.0, 0.62, 2)
        if deck % 4 == 3:
            # A deck without windows, of machines and grilles.
            x = 0
            while x < SIZE:
                wide = min(int(random.integers(3, 9)) * 16, SIZE - x)
                if random.random() < 0.4:
                    layer.slats(x + 3, top + 14, wide - 6, 40, 8)
                else:
                    layer.box(x + 3, top + 14, wide - 6, 42, float(random.uniform(-4, 6)),
                              float(random.uniform(0.45, 0.85)))
                x += wide
            continue
        x = 0
        while x < SIZE:
            count = min(int(random.integers(2, 9)), (SIZE - x) // 32)
            kind = random.random()
            layer.box(x + 1, top + 9, count * 32 - 2, 53, 2.0, float(random.uniform(0.7, 0.88)))
            if kind < 0.72:
                glow = random.random() < 0.62
                for one in range(count):
                    at = x + one * 32 + 7
                    layer.box(at, top + 22, 18, 22, -5.0, 0.05, 1)
                    layer.rough[layer.part(at, top + 22, 18, 22)] = 0.1
                    if glow and random.random() < 0.85:
                        shine = float(random.uniform(0.45, 1.0))
                        layer.light[layer.part(at + 1, top + 23, 16, 20)] = shine
                        layer.light[layer.part(at + 1, top + 23, 16, 5)] = shine * 0.55
            x += count * 32
    keep = layer.light > 0
    wear(layer, 0.35, 0.5)
    layer.tone[keep] = 0.1
    return layer


def container() -> Layer:
    """One side of a container on the whole layer: ribs, frame, doors and marks."""
    layer = Layer(41)
    phase = (np.arange(SIZE) * 34 / SIZE) % 1.0
    rib = np.clip(np.abs(phase - 0.5) * 6.0 - 0.8, 0, 1) * 9.0
    layer.height += rib[None, :].astype(np.float32)
    layer.tone[:] = 0.82
    layer.tone *= (0.86 + 0.16 * rib / 9.0)[None, :].astype(np.float32)
    for y in (0, SIZE - 70):
        layer.box(0, y, SIZE, 70, 14.0, 0.66, 8)
    for x in (0, SIZE - 24):
        layer.box(x, 0, 24, SIZE, 14.0, 0.62, 5)
    for x, y in ((0, 0), (SIZE - 34, 0), (0, SIZE - 90), (SIZE - 34, SIZE - 90)):
        layer.box(x, y, 34, 90, 6.0, 0.4, 4)
    layer.box(690, 180, 190, 300, 2.0, 0.95, 2)
    for line in range(5):
        layer.tone[layer.part(706, 210 + line * 50, int(layer.random.integers(60, 158)), 26)] = 0.25
    wear(layer, 0.5, 1.0)
    return layer


def cells() -> Layer:
    """Panels that take or shed heat: dark cells between thin rails."""
    layer = Layer(53)
    random = layer.random
    for column in range(16):
        for row in range(8):
            layer.box(column * 64 + 2, row * 128 + 2, 60, 124, 3.0,
                      float(random.uniform(0.72, 0.92)), 1)
    for row in range(4):
        layer.pipe(0, row * 256 + 122, SIZE, 12, 9.0, 0.95, False)
    for column in range(4):
        layer.box(column * 256 - 6, 0, 12, SIZE, 8.0, 0.98, 2)
    layer.rough[:] = 0.3
    layer.tone *= 0.9 + 0.2 * cloud(random, 6)
    return layer


def slabs() -> Layer:
    """A floor to land on: slabs, joints, drains and burnt stains."""
    layer = Layer(67)
    random = layer.random
    for x, y, wide, high in cut(random, 0, 0, SIZE, SIZE, 128, 64):
        layer.box(x + 1, y + 1, wide - 2, high - 2, 4.0, float(random.uniform(0.74, 0.9)), 2)
    for _ in range(9):
        x, y = (int(v) * 64 for v in random.integers(0, 16, 2))
        layer.slats(x + 6, y + 6, int(random.integers(1, 5)) * 64 - 12, 20, 6, 4.0)
    for _ in range(14):
        layer.disc(*(int(v) for v in random.integers(0, SIZE, 2)), int(random.integers(8, 18)), 2.0, 0.5, 1)
    layer.tone *= 1.0 - 0.4 * np.clip(cloud(random, 5) * 2.6 - 1.35, 0, 1)
    wear(layer, 0.0, 0.5)
    layer.rough += 0.12
    return layer


LAYERS = [plating, machinery, decks, container, cells, slabs]


def main() -> None:
    tones, shapes = [], []
    for draw in LAYERS:
        layer = draw()
        # A pixel stands for 1.6 cm or more: the slope is softened a little, the hollows are the
        # places lower than what surrounds them.
        height = layer.height
        slope_x = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) / 2.0
        slope_y = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) / 2.0
        flat = 1.0 / np.sqrt(slope_x ** 2 + slope_y ** 2 + 4.0)
        around = height
        for reach in (3, 6, 12):
            around = (around + np.roll(around, reach, 0) + np.roll(around, -reach, 0)
                      + np.roll(around, reach, 1) + np.roll(around, -reach, 1)) / 5.0
        hollow = np.clip(1.0 - np.maximum(around - height, 0) / 11.0, 0.25, 1.0)
        tones.append(np.dstack([layer.tone, layer.metal, layer.light, layer.rough]))
        shapes.append(np.dstack([0.5 - slope_x * flat * 0.5, 0.5 + slope_y * flat * 0.5, hollow]))
    for name, images in (("tone", tones), ("shape", shapes)):
        column = np.clip(np.concatenate(images) * 255.0 + 0.5, 0, 255).astype(np.uint8)
        Image.fromarray(column).save(OUT / f"structure_{name}.png", optimize=True)


if __name__ == "__main__":
    main()
