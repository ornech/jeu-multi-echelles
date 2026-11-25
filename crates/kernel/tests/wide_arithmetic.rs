//! SD-T02 (`specs/noyau/outillage-du-depot.md`): the product of two maximal `u64`, computed in
//! `u128`, is exact and does not overflow.

#[test]
fn sd_t02_the_product_of_two_maximal_u64_is_exact_in_u128() {
    // (2^64 - 1)^2 = 340282366920938463426481119284349108225, written as an integer reference.
    const REFERENCE: u128 = 340_282_366_920_938_463_426_481_119_284_349_108_225;
    let product = u128::from(u64::MAX) * u128::from(u64::MAX);
    assert_eq!(product, REFERENCE);
}
