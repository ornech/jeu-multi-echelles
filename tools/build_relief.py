#!/usr/bin/env python3
"""Draw the maps of slopes of the bodies from their measured heights (specs/noyau/carte-textures.md, 3.3).

Usage: build_relief.py <heights> <radius in metres> <metres a unit> <longitude at the left edge>
       <longitude at the centre of the result> <light file> <fine file>

<heights> is an equirectangular grid, north up, of longitudes growing to the right: a GeoTIFF, or the
raw 16-bit big-endian image of the PDS. Each pixel of a result holds the rise to the east (red) and to
the north (green), in metres a metre: 0.5 + 0.5 * sign * sqrt(|slope| / MOST), finer near the flat.
Needs numpy and Pillow; downloads nothing.
"""

import hashlib
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image

MOST = 1.0
LIGHT, FINE = 2048, 8192
# The tags of a TIFF.
BITS, COMPRESSION, STRIPS, SAMPLE_FORMAT = 258, 259, 273, 339


def heights(path: Path) -> np.ndarray:
    if path.suffix == ".img":
        flat = np.fromfile(path, ">i2")
        rows = math.isqrt(flat.size // 2)
        return flat.reshape(rows, rows * 2).astype(np.float32)
    Image.MAX_IMAGE_PIXELS = None
    with Image.open(path) as image:
        tags, (columns, rows) = image.tag_v2, image.size
        if tags[COMPRESSION] != 1:
            return np.maximum(np.asarray(image).astype(np.float32), 0.0)
        # Read as they lie, one row after the other: Pillow takes the signed heights for others.
        kind = {1: "u", 2: "i", 3: "f"}[tags.get(SAMPLE_FORMAT, (1,))[0]]
        of = np.dtype(f"<{kind}{tags[BITS][0] // 8}")
        first = tags[STRIPS][0]
    found = np.fromfile(path, of, rows * columns, offset=first).reshape(rows, columns)
    found = found.astype(np.float32)
    # What was not measured lies flat, at the median height.
    missing = found <= -32768
    if missing.any():
        found[missing] = np.median(found[~missing][::97])
    return found


def narrowed(grid: np.ndarray, width: int) -> np.ndarray:
    """The means of the grid over the pixels of a map `width` wide."""
    return np.asarray(Image.fromarray(grid, "F").resize((width, width // 2), Image.BOX))


def without_shape(grid: np.ndarray) -> np.ndarray:
    """The heights left once taken off the flattening of the body: the view draws a true sphere."""
    rows, columns = grid.shape
    latitude = ((0.5 - (np.arange(rows) + 0.5) / rows) * math.pi)[:, None]
    longitude = ((np.arange(columns) + 0.5) / columns * 2.0 * math.pi)[None, :]
    x = np.cos(latitude) * np.cos(longitude)
    y = np.cos(latitude) * np.sin(longitude)
    z = np.broadcast_to(np.sin(latitude), grid.shape)
    shape = [np.ones(grid.shape), x, y, z, x * y, y * z, x * z, x * x - y * y, z * z]
    few = np.stack([part[::16, ::16].ravel() for part in shape], 1)
    weight = np.sqrt(np.broadcast_to(np.cos(latitude), grid.shape)[::16, ::16].ravel())
    parts = np.linalg.lstsq(few * weight[:, None], grid[::16, ::16].ravel() * weight, None)[0]
    return grid - sum(part * share for part, share in zip(shape, parts)).astype(np.float32)


def slopes(grid: np.ndarray, radius: float) -> np.ndarray:
    rows, columns = grid.shape
    step = math.pi * radius / rows
    latitude = (0.5 - (np.arange(rows) + 0.5) / rows) * math.pi
    around = np.maximum(np.cos(latitude), 0.02)[:, None]
    east = (np.roll(grid, -1, 1) - np.roll(grid, 1, 1)) / (2.0 * step * around)
    # Over a pole, the row beyond is the same one, half a turn away.
    above = np.vstack([np.roll(grid[:1], columns // 2, 1), grid[:-1]])
    below = np.vstack([grid[1:], np.roll(grid[-1:], columns // 2, 1)])
    return np.dstack([east, (above - below) / (2.0 * step)])


def drawn(slope: np.ndarray) -> Image.Image:
    kept = np.clip(slope / MOST, -1.0, 1.0)
    told = np.rint((0.5 + 0.5 * np.sign(kept) * np.sqrt(np.abs(kept))) * 254.0).astype(np.uint8)
    return Image.fromarray(np.dstack([told, np.full(told.shape[:2], 127, np.uint8)]), "RGB")


def main() -> None:
    source, radius, unit, left, centre, light, fine = sys.argv[1:]
    grid = heights(Path(source)) * float(unit)
    shift = (float(centre) - 180.0 - float(left)) / 360.0 * grid.shape[1]
    grid = np.roll(grid, -round(shift), 1)
    for width, name in ((LIGHT, light), (FINE, fine)):
        slope = slopes(without_shape(narrowed(grid, width)), float(radius))
        # Lossless when light; the grain of a JPEG does not show in the fine one.
        drawn(slope).save(name, quality=93, subsampling=0)
        steep = np.percentile(np.hypot(slope[..., 0], slope[..., 1]), [50, 90, 99])
        print(name, "slopes", steep.round(3), hashlib.sha256(Path(name).read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
