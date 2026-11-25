// Faulty file (SD-T01): float arithmetic must fail clippy.
pub fn half(x: f64) -> f64 {
    x / 2.0
}
