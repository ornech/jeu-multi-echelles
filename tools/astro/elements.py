"""Frame rotation and osculating orbital elements from a state vector."""

import math

from astro_error import AstroError

# Below these relative values the periapsis or the node is undefined and set to zero.
UNDEFINED = 1e-11


def to_ecliptic(vector, obliquity_arcsec):
    """Rotates an equatorial J2000 vector about the x axis into the ecliptic frame."""
    angle = math.radians(obliquity_arcsec / 3600.0)
    x, y, z = vector
    return [
        x,
        math.cos(angle) * y + math.sin(angle) * z,
        -math.sin(angle) * y + math.cos(angle) * z,
    ]


def from_state(position, velocity, gm):
    """Elliptic elements of a state (km, km/s) around a body of parameter gm (km3/s2)."""
    distance = _norm(position)
    momentum = _cross(position, velocity)
    if distance == 0 or _norm(momentum) == 0 or gm <= 0:
        raise AstroError("degenerate state: no orbit")
    inverse_axis = 2.0 / distance - _dot(velocity, velocity) / gm
    eccentricity = [
        c / gm - p / distance for c, p in zip(_cross(velocity, momentum), position)
    ]
    e = _norm(eccentricity)
    if inverse_axis <= 0 or e >= 1:
        raise AstroError("the orbit is not closed")
    a = 1.0 / inverse_axis

    normal = [c / _norm(momentum) for c in momentum]
    tilt = math.hypot(normal[0], normal[1])
    inclination = math.atan2(tilt, normal[2])
    node = math.atan2(normal[0], -normal[1]) if tilt > UNDEFINED else 0.0
    node_axis = [math.cos(node), math.sin(node), 0.0]
    if e > UNDEFINED:
        periapsis = math.atan2(
            _dot(_cross(node_axis, eccentricity), normal), _dot(node_axis, eccentricity)
        )
    else:
        periapsis = 0.0
    across = _cross(normal, node_axis)
    p_axis = [math.cos(periapsis) * n + math.sin(periapsis) * m for n, m in zip(node_axis, across)]
    q_axis = _cross(normal, p_axis)
    true_anomaly = math.atan2(_dot(position, q_axis), _dot(position, p_axis))
    eccentric = math.atan2(
        math.sqrt(1.0 - e * e) * math.sin(true_anomaly), e + math.cos(true_anomaly)
    )
    mean = eccentric - e * math.sin(eccentric)
    return {
        "a_km": a,
        "e": e,
        "i_deg": math.degrees(inclination),
        "node_deg": math.degrees(node) % 360.0,
        "peri_arg_deg": math.degrees(periapsis) % 360.0,
        "mean_anomaly_deg": math.degrees(mean) % 360.0,
        "mean_motion_deg_per_day": math.degrees(math.sqrt(gm / a ** 3)) * 86400.0,
    }


def _dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def _norm(a):
    return math.sqrt(_dot(a, a))


def _cross(a, b):
    return [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
