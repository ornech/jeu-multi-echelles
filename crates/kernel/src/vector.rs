//! Vectors of the plane in integers, for the trajectories.

pub(crate) type Vector = [i128; 2];

/// Fraction bits of a direction.
pub(crate) const UNIT: u32 = 40;
/// A longer length is squared without its last bits.
const SQUARED_BITS: u32 = 62;

pub(crate) fn dot(a: Vector, b: Vector) -> i128 {
    a[0] * b[0] + a[1] * b[1]
}

/// Positive when `b` is to the left of `a`.
pub(crate) fn cross(a: Vector, b: Vector) -> i128 {
    a[0] * b[1] - a[1] * b[0]
}

pub(crate) fn length(vector: Vector) -> i128 {
    let widest = vector[0].unsigned_abs().max(vector[1].unsigned_abs());
    let dropped = (u128::BITS - widest.leading_zeros()).saturating_sub(SQUARED_BITS);
    let [x, y] = vector.map(|axis| axis >> dropped);
    isqrt(x * x + y * y) << dropped
}

/// The direction of a vector, none for no vector.
pub(crate) fn unit(vector: Vector) -> Vector {
    let length = length(vector).max(1);
    vector.map(|axis| (axis << UNIT) / length)
}

pub(crate) fn scaled(vector: Vector, length: i128) -> Vector {
    unit(vector).map(|axis| (axis * length) >> UNIT)
}

pub(crate) fn isqrt(value: i128) -> i128 {
    value.max(0).unsigned_abs().isqrt() as i128
}
