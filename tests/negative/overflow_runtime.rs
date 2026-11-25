// Faulty file (SD-T03): an integer addition that overflows at run time must fail the release tests.
#[test]
fn overflows() {
    let x: u8 = core::hint::black_box(255);
    let y = x + core::hint::black_box(1);
    assert_eq!(y, 0);
}
