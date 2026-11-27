"""Minimal reader of SPICE SPK files: DAF container, type 2 (Chebyshev) segments only."""

import re
import struct
from collections import namedtuple

from astro_error import AstroError

RECORD = 1024
J2000_EQUATORIAL = 1
CHEBYSHEV_POSITION = 2

Segment = namedtuple("Segment", "start end target center frame kind first last")

_NUMBER = r"[-+]?\d+(?:\.\d*)?(?:[eE][-+]?\d+)?"
# Table of the planetary kernel: name, AU**3/DAY**2, mass ratio, KM**3/SEC**2.
_NAMED_GM = re.compile(rf"^\s*(GM[0-9A-Z])\s+{_NUMBER}\s+{_NUMBER}\s+({_NUMBER})\s*$")
# Table of a satellite kernel: body name, NAIF code, KM**3/SEC**2, NDIV, NDEG, model.
_BODY_GM = re.compile(rf"^\s*[A-Za-z]+\s+(\d+)\s+({_NUMBER})\s+\d+\s+\d+\s+[A-Z]+\s*$")


class SpkFile:
    def __init__(self, data, name):
        self.data = data
        self.name = name
        if len(data) < RECORD or data[:7] != b"DAF/SPK" or data[88:96] != b"LTL-IEEE":
            raise AstroError(f"{name}: not a little-endian SPK file")
        try:
            nd, ni = struct.unpack_from("<ii", data, 8)
            if (nd, ni) != (2, 6):
                raise AstroError(f"{name}: unexpected summary format")
            self.first_summary = struct.unpack_from("<i", data, 76)[0]
            self.segments = self._read_segments()
        except struct.error as error:
            raise AstroError(f"{name}: truncated file") from error

    def _read_segments(self):
        segments, record, seen = [], self.first_summary, set()
        while record:
            if record in seen or record < 2:
                raise AstroError(f"{self.name}: broken summary chain")
            seen.add(record)
            base = (record - 1) * RECORD
            following, _, count = struct.unpack_from("<ddd", self.data, base)
            for k in range(int(count)):
                segments.append(Segment(*struct.unpack_from("<dd6i", self.data, base + 24 + 40 * k)))
            record = int(following)
        return segments

    def comments(self):
        """Text of the comment area (records between the file record and the first summary)."""
        end = (self.first_summary - 1) * RECORD
        chunks = [self.data[at:at + 1000] for at in range(RECORD, end, RECORD)]
        text = b"".join(chunks).split(b"\x04")[0]
        return text.replace(b"\0", b"\n").decode("latin-1")

    def gm(self, key):
        """Gravitational parameter (km3/s2) read from the comments, by name or NAIF code."""
        values = set()
        for line in self.comments().split("\n"):
            match = _NAMED_GM.match(line) or _BODY_GM.match(line)
            if match and match.group(1) == key:
                values.add(float(match.group(2)))
        if len(values) != 1:
            problem = "absent" if not values else "ambiguous"
            raise AstroError(f"{self.name}: gravitational parameter {key} {problem}")
        return values.pop()

    def relative_state(self, target, center, et):
        """Position (km) and velocity (km/s) of target minus center, J2000 equatorial."""
        position, velocity, root = self._state(target, et)
        center_position, center_velocity, center_root = self._state(center, et)
        if root != center_root:
            raise AstroError(f"{self.name}: bodies {target} and {center} are not connected")
        return (
            [a - b for a, b in zip(position, center_position)],
            [a - b for a, b in zip(velocity, center_velocity)],
        )

    def _state(self, code, et):
        """State of a body relative to the end of its chain of centers, and that end."""
        position, velocity, visited = [0.0] * 3, [0.0] * 3, set()
        if not any(code in (s.target, s.center) for s in self.segments):
            raise AstroError(f"{self.name}: body code {code} absent")
        while True:
            candidates = [s for s in self.segments if s.target == code]
            if not candidates:
                return position, velocity, code
            covering = [s for s in candidates if s.start <= et <= s.end]
            if not covering:
                raise AstroError(f"{self.name}: date outside the coverage of body code {code}")
            if code in visited:
                raise AstroError(f"{self.name}: loop in the chain of centers at {code}")
            visited.add(code)
            step_position, step_velocity = self._evaluate(covering[-1], et)
            position = [a + b for a, b in zip(position, step_position)]
            velocity = [a + b for a, b in zip(velocity, step_velocity)]
            code = covering[-1].center

    def _evaluate(self, segment, et):
        if segment.kind != CHEBYSHEV_POSITION or segment.frame != J2000_EQUATORIAL:
            raise AstroError(
                f"{self.name}: body code {segment.target} uses type {segment.kind}, "
                f"frame {segment.frame}; only type 2 in frame 1 is read"
            )
        try:
            init, length, size, count = struct.unpack_from("<4d", self.data, 8 * (segment.last - 4))
            size, count = int(size), int(count)
            index = min(max(int((et - init) / length), 0), count - 1)
            at = 8 * (segment.first - 1 + index * size)
            record = struct.unpack_from(f"<{size}d", self.data, at)
        except (struct.error, ZeroDivisionError) as error:
            raise AstroError(f"{self.name}: unreadable segment for {segment.target}") from error
        middle, radius = record[0], record[1]
        terms = (size - 2) // 3
        s = (et - middle) / radius
        values, slopes = _chebyshev(s, terms)
        position, velocity = [], []
        for axis in range(3):
            coefficients = record[2 + axis * terms:2 + (axis + 1) * terms]
            position.append(sum(c * t for c, t in zip(coefficients, values)))
            velocity.append(sum(c * d for c, d in zip(coefficients, slopes)) / radius)
        return position, velocity


def _chebyshev(s, terms):
    """Chebyshev polynomials of the first kind and their derivatives at s."""
    values, slopes = [1.0, s], [0.0, 1.0]
    for k in range(2, terms):
        values.append(2.0 * s * values[k - 1] - values[k - 2])
        slopes.append(2.0 * values[k - 1] + 2.0 * s * slopes[k - 1] - slopes[k - 2])
    return values[:terms], slopes[:terms]
