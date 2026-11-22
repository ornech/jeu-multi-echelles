//! RFC 8785 test vectors, copied from the RFC text (Appendix B table, sections 3.2.2 and 3.2.3).
//! Nothing here is invented: each expected value is the RFC's.

use serde_json::Value;
use serde_json_canonicalizer::to_string;

/// Appendix B, Table 1: (IEEE 754 bits in hex, expected JSON representation).
const NUMBERS: &[(u64, &str)] = &[
    (0x0000000000000000, "0"),
    (0x8000000000000000, "0"),
    (0x0000000000000001, "5e-324"),
    (0x8000000000000001, "-5e-324"),
    (0x7fefffffffffffff, "1.7976931348623157e+308"),
    (0xffefffffffffffff, "-1.7976931348623157e+308"),
    (0x4340000000000000, "9007199254740992"),
    (0xc340000000000000, "-9007199254740992"),
    (0x4430000000000000, "295147905179352830000"),
    (0x44b52d02c7e14af5, "9.999999999999997e+22"),
    (0x44b52d02c7e14af6, "1e+23"),
    (0x44b52d02c7e14af7, "1.0000000000000001e+23"),
    (0x444b1ae4d6e2ef4e, "999999999999999700000"),
    (0x444b1ae4d6e2ef4f, "999999999999999900000"),
    (0x444b1ae4d6e2ef50, "1e+21"),
    (0x3eb0c6f7a0b5ed8c, "9.999999999999997e-7"),
    (0x3eb0c6f7a0b5ed8d, "0.000001"),
    (0x41b3de4355555553, "333333333.3333332"),
    (0x41b3de4355555554, "333333333.33333325"),
    (0x41b3de4355555555, "333333333.3333333"),
    (0x41b3de4355555556, "333333333.3333334"),
    (0x41b3de4355555557, "333333333.33333343"),
    (0xbecbf647612f3696, "-0.0000033333333333333333"),
    (0x43143ff3c1cb0959, "1424953923781206.2"),
];

#[test]
fn appendix_b_number_serialization() {
    for (bits, expected) in NUMBERS {
        let value = f64::from_bits(*bits);
        let got = to_string(&value).unwrap_or_else(|e| panic!("{bits:016x}: error {e}"));
        assert_eq!(&got, expected, "IEEE 754 {bits:016x}");
    }
}

#[test]
fn appendix_b_nan_and_infinity_are_errors() {
    // Table rows 7fffffffffffffff (NaN) and 7ff0000000000000 (Infinity): no representation.
    for bits in [0x7fffffffffffffffu64, 0x7ff0000000000000] {
        assert!(to_string(&f64::from_bits(bits)).is_err(), "{bits:016x}");
    }
}

#[test]
fn section_3_2_2_primitive_types_are_normalized() {
    // Input as printed in the RFC (parsed, then canonicalized); the expected output is the one
    // printed in section 3.2.3 (the RFC wraps the line for display only).
    let input = r#"{
       "numbers": [333333333.33333329, 1E30, 4.50,
                   2e-3, 0.000000000000000000000000001],
       "string": "\u20ac$\u000F\u000aA'\u0042\u0022\u005c\\\"\/",
       "literals": [null, true, false]
     }"#;
    let expected = concat!(
        r#"{"literals":[null,true,false],"numbers":[333333333.3333333,"#,
        r#"1e+30,4.5,0.002,1e-27],"string":"€$\u000f\nA'B\"\\\\\"/"}"#
    );
    let value: Value = serde_json::from_str(input).unwrap();
    assert_eq!(to_string(&value).unwrap(), expected);
}

#[test]
fn section_3_2_3_properties_are_sorted_by_utf16_code_units() {
    let input = r#"{
       "€": "Euro Sign",
       "\r": "Carriage Return",
       "דּ": "Hebrew Letter Dalet With Dagesh",
       "1": "One",
       "😀": "Emoji: Grinning Face",
       "\u0080": "Control",
       "ö": "Latin Small Letter O With Diaeresis"
     }"#;
    let expected_order = [
        "Carriage Return",
        "One",
        "Control",
        "Latin Small Letter O With Diaeresis",
        "Euro Sign",
        "Emoji: Grinning Face",
        "Hebrew Letter Dalet With Dagesh",
    ];
    let value: Value = serde_json::from_str(input).unwrap();
    let canonical = to_string(&value).unwrap();
    let positions: Vec<usize> = expected_order
        .iter()
        .map(|v| {
            canonical
                .find(&format!("\"{v}\""))
                .unwrap_or_else(|| panic!("{v} missing"))
        })
        .collect();
    assert!(
        positions.windows(2).all(|w| w[0] < w[1]),
        "order: {canonical}"
    );
}

#[test]
fn nested_objects_are_sorted_and_array_order_is_kept() {
    // Rules of section 3.2.3: recursive sorting; array element order is never changed.
    let value: Value =
        serde_json::from_str(r#"{"b":[{"z":1,"a":2},3,1],"a":{"y":0,"x":0}}"#).unwrap();
    assert_eq!(
        to_string(&value).unwrap(),
        r#"{"a":{"x":0,"y":0},"b":[{"a":2,"z":1},3,1]}"#
    );
}
