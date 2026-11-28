"""Minimal reader of SPICE SPK files: DAF container, segments of types 2, 3 and 17."""

import math
import re
import struct
from collections import namedtuple

from astro_error import AstroError

RECORD = 1024
J2000_EQUATORIAL = 1
CHEBYSHEV_POSITION = 2
CHEBYSHEV_STATE = 3
PRECESSING_ELEMENTS = 17
# Coefficient sets per Chebyshev record: position alone, or position and velocity.
SETS = {CHEBYSHEV_POSITION: 3, CHEBYSHEV_STATE: 6}

Segment = namedtuple("Segment", "start end target center frame kind first last")

_NUMBER = r"[-+]?\d+(?:\.\d*)?(?:[eE][-+]?\d+)?"
# Table of the planetary kernel: name, AU**3/DAY**2, mass ratio, KM**3/SEC**2.
_NAMED_GM = re.compile(rf"^\s*(GM[0-9A-Z])\s+{_NUMBER}\s+{_NUMBER}\s+({_NUMBER})\s*$")
# Table of a satellite kernel: body name, NAIF code, KM**3/SEC**2, NDIV, NDEG, model.
_BODY_ROW = re.compile(
    r"^\s*(\S+)\s+(\d+)\s+([-+]?\d+(?:\.\d*)?(?:[eEdD][-+]?\d+)?)\s+\d+\s+\d+\s+[A-Z]+\s*$"
)


class SpkFile:
    def __init__(self, data, name):
        self.data = data
        self.name = name
        self._tables = None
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

    def body_row(self, code):
        """Name and parameter (km3/s2) of the first table row carrying the code, or None."""
        return self._read_tables()[1].get(str(code))

    def _read_tables(self):
        if self._tables is None:
            named, rows = {}, {}
            for line in self.comments().split("\n"):
                match = _NAMED_GM.match(line)
                if match:
                    named.setdefault(match.group(1), set()).add(float(match.group(2)))
                match = _BODY_ROW.match(line)
                if match:
                    value = float(match.group(3).replace("D", "E").replace("d", "e"))
                    rows.setdefault(match.group(2), (match.group(1), value))
            self._tables = named, rows
        return self._tables

    def gm(self, key):
        """Gravitational parameter (km3/s2) read from the comments, by name or NAIF code.

        A code takes its first table row; a name must have a single value.
        """
        row = self.body_row(key)
        if row is not None:
            return row[1]
        values = self._read_tables()[0].get(key, set())
        if len(values) != 1:
            problem = "absent" if not values else "ambiguous"
            raise AstroError(f"{self.name}: gravitational parameter {key} {problem}")
        return next(iter(values))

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
        known = segment.kind in SETS or segment.kind == PRECESSING_ELEMENTS
        if not known or segment.frame != J2000_EQUATORIAL:
            raise AstroError(
                f"{self.name}: body code {segment.target} uses type {segment.kind}, "
                f"frame {segment.frame}; only types 2, 3 and 17 in frame 1 are read"
            )
        if segment.kind == PRECESSING_ELEMENTS:
            return self._precessing(segment, et)
        try:
            init, length, size, count = struct.unpack_from("<4d", self.data, 8 * (segment.last - 4))
            size, count = int(size), int(count)
            index = min(max(int((et - init) / length), 0), count - 1)
            at = 8 * (segment.first - 1 + index * size)
            record = struct.unpack_from(f"<{size}d", self.data, at)
        except (struct.error, ZeroDivisionError) as error:
            raise AstroError(f"{self.name}: unreadable segment for {segment.target}") from error
        middle, radius = record[0], record[1]
        sets = SETS[segment.kind]
        terms = (size - 2) // sets
        s = (et - middle) / radius
        values, slopes = _chebyshev(s, terms)
        series = [record[2 + k * terms:2 + (k + 1) * terms] for k in range(sets)]
        position = [sum(c * t for c, t in zip(series[axis], values)) for axis in range(3)]
        if segment.kind == CHEBYSHEV_STATE:
            velocity = [sum(c * t for c, t in zip(series[axis], values)) for axis in range(3, 6)]
        else:
            velocity = [
                sum(c * d for c, d in zip(series[axis], slopes)) / radius for axis in range(3)
            ]
        return position, velocity

    def _precessing(self, segment, et):
        """State from equinoctial elements whose periapsis and node turn at constant rates."""
        try:
            (epoch, a, h0, k0, longitude, p0, q0, apsides, motion, node, pole_ra,
             pole_dec) = struct.unpack_from("<12d", self.data, 8 * (segment.first - 1))
        except struct.error as error:
            raise AstroError(f"{self.name}: unreadable segment for {segment.target}") from error
        elapsed = et - epoch
        cosine, sine = math.cos(apsides * elapsed), math.sin(apsides * elapsed)
        h, k = h0 * cosine + k0 * sine, k0 * cosine - h0 * sine
        cosine, sine = math.cos(node * elapsed), math.sin(node * elapsed)
        p, q = p0 * cosine + q0 * sine, q0 * cosine - p0 * sine
        squared = h * h + k * k
        if not squared < 1 or a <= 0:
            raise AstroError(f"{self.name}: body code {segment.target} has no closed orbit")

        # Eccentric longitude F: mean = F + h cos F - k sin F, increasing in F.
        mean = longitude + math.fmod(motion * elapsed, 2.0 * math.pi)
        low, high = mean - 1.0, mean + 1.0
        for _ in range(100):
            middle = 0.5 * (low + high)
            if middle + h * math.cos(middle) - k * math.sin(middle) > mean:
                high = middle
            else:
                low = middle
        cosine, sine = math.cos(low), math.sin(low)

        beta = 1.0 / (1.0 + math.sqrt(1.0 - squared))
        x = a * ((1.0 - beta * h * h) * cosine + h * k * beta * sine - k)
        y = a * ((1.0 - beta * k * k) * sine + h * k * beta * cosine - h)
        # The anomaly advances at (motion - apsides) inside an ellipse that itself turns,
        # relative to the node, at (apsides - node).
        rate = (motion - apsides) / (1.0 - h * sine - k * cosine)
        turn = apsides - node
        dx = a * rate * (h * k * beta * cosine - (1.0 - beta * h * h) * sine) - turn * y
        dy = a * rate * ((1.0 - beta * k * k) * cosine - h * k * beta * sine) + turn * x

        scale = 1.0 / (1.0 + p * p + q * q)
        f = [scale * (1.0 - p * p + q * q), scale * 2.0 * p * q, -scale * 2.0 * p]
        g = [scale * 2.0 * p * q, scale * (1.0 + p * p - q * q), scale * 2.0 * q]
        position = [x * fi + y * gi for fi, gi in zip(f, g)]
        velocity = [dx * fi + dy * gi for fi, gi in zip(f, g)]
        velocity[0] -= node * position[1]
        velocity[1] += node * position[0]

        # From the reference plane of the given pole to J2000.
        sin_ra, cos_ra = math.sin(pole_ra), math.cos(pole_ra)
        sin_dec, cos_dec = math.sin(pole_dec), math.cos(pole_dec)
        axes = (
            (-sin_ra, cos_ra, 0.0),
            (-cos_ra * sin_dec, -sin_ra * sin_dec, cos_dec),
            (cos_ra * cos_dec, sin_ra * cos_dec, sin_dec),
        )
        return tuple(
            [sum(vector[j] * axes[j][i] for j in range(3)) for i in range(3)]
            for vector in (position, velocity)
        )


def _chebyshev(s, terms):
    """Chebyshev polynomials of the first kind and their derivatives at s."""
    values, slopes = [1.0, s], [0.0, 1.0]
    for k in range(2, terms):
        values.append(2.0 * s * values[k - 1] - values[k - 2])
        slopes.append(2.0 * values[k - 1] + 2.0 * s * slopes[k - 1] - slopes[k - 2])
    return values[:terms], slopes[:terms]
