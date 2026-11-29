//! Frozen reference of the canonical form (CD-T03, `specs/noyau/canonicalisation-directe.md`).
//!
//! Every expected value below was produced by the tree-based canonicalization
//! (`Value`) BEFORE the direct canonicalization existed, and is never recomputed
//! to make a test pass. The fact chain depends on `tests/data/catalogue-test.json`:
//! if that file changes, this test fails and the reference must be regenerated
//! from a build of the kernel that predates the change under test.

//
// MM-8 (docs/revue-litterature-mondes-massifs.md): these frozen canonical bytes and state hashes are the
// reference fingerprints of the simulation. Skeleton part only: the same values on a second target
// platform are due before G2.

mod common;

use kernel::{Hash, JournalHeader, state_hash, to_canonical_bytes};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
struct Inner {
    zeta: i64,
    alpha: Option<u8>,
    unit: (),
}

#[derive(Serialize)]
enum Shape {
    Unit,
    Newtype(i64),
    Tuple(u8, String),
    Struct { b: bool, a: Vec<u16> },
}

/// Fields are declared out of key order on purpose.
#[derive(Serialize)]
struct Sample {
    z_last: String,
    a_first: u64,
    m: BTreeMap<String, Inner>,
    shapes: Vec<Shape>,
    big: u64,
    small: i32,
    min64: i64,
    empty_s: String,
    empty_v: Vec<u8>,
    empty_m: BTreeMap<String, u8>,
    ch: char,
}

fn sample() -> Sample {
    let mut m = BTreeMap::new();
    m.insert(
        "é".to_string(),
        Inner {
            zeta: -1,
            alpha: None,
            unit: (),
        },
    );
    m.insert(
        "b\"\\".to_string(),
        Inner {
            zeta: i64::MIN,
            alpha: Some(7),
            unit: (),
        },
    );
    m.insert(
        "A".to_string(),
        Inner {
            zeta: 0,
            alpha: Some(0),
            unit: (),
        },
    );
    Sample {
        z_last: "tab\t nl\n cr\r bs\u{8} ff\u{c} nul\u{0} us\u{1f} del\u{7f} \"q\" \\ é €  😀"
            .to_string(),
        a_first: u64::MAX,
        m,
        shapes: vec![
            Shape::Unit,
            Shape::Newtype(i64::MAX),
            Shape::Tuple(255, "x".into()),
            Shape::Struct {
                b: true,
                a: vec![1, 65535],
            },
        ],
        big: u64::MAX,
        small: i32::MIN,
        min64: i64::MIN,
        empty_s: String::new(),
        empty_v: vec![],
        empty_m: BTreeMap::new(),
        ch: '\u{1}',
    }
}

#[test]
fn the_canonical_bytes_of_a_sample_value_are_frozen() {
    let expected: String = concat!(r##"{"a_first":18446744073709551615,"big":18446744073709551615,"ch":"\u0001","empty_m":{},"empty_s":"","empty_v":[],"m":{"A":{"alpha":0,"unit":null,"zeta":0},"b\"\\":{"alpha":7,"unit":null,"zeta":-9223372036854775808},"é":{"alpha":null,"unit":null,"zeta":-1}},"min64":-9223372036854775808,"shapes":["Unit",{"Newtype":9223372036854775807},{"Tuple":[255,"x"]},{"Struct":{"a":[1,65535],"b":true}}],"small":-2147483648,"z_last":"tab\t nl\n cr\r bs\b ff\f nul\u0000 us\u001f del"##, "\u{7f}", r##" \"q\" \\ é €  😀"}"##).to_string();
    let bytes = to_canonical_bytes(&sample()).unwrap();
    assert_eq!(String::from_utf8(bytes).unwrap(), expected);
}

#[test]
fn the_state_hash_of_a_sample_value_is_frozen() {
    assert_eq!(
        state_hash(&sample()).unwrap().to_hex(),
        "5f8c914595e3872339e6dc534c5209681c2b27954b5306e117147909d20e9d06"
    );
}

#[test]
fn the_header_bytes_and_hash_are_frozen() {
    let header = JournalHeader {
        seed: 0x1234_5678_9abc_def0,
        ..JournalHeader::UNSEEDED
    };
    let bytes = header.canonical_bytes();
    assert_eq!(
        String::from_utf8(bytes.clone()).unwrap(),
        concat!(
            r#"{"draw_algorithm_version":1,"rules_hash":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,"#,
            r#"0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"schema_version":1,"seed":1311768467463790320}"#
        )
    );
    assert_eq!(
        Hash::of(&bytes).to_hex(),
        "e40f6fca85caccd9fd206580887037aaac196ea64509b03fc33cf0846e75482a"
    );
}

#[test]
fn the_fact_hashes_of_the_test_catalogue_chain_are_frozen() {
    const CHAIN: [&str; 28] = [
        "9520c5b6dc8927cdac0dcac29a24e828b1c529c0712cc5b3295dc8a92ab1b002",
        "e869620fa46d029dd4ab53d97b4e354f7d706a9acdabd0af50477200acb32e15",
        "ed28cd596dab4ea20f265f3423ab8412fbcbbf9b859ba3619bfa0de5af1b1a2f",
        "d3e490d7083c3bb837da64d6790fc1200e365bd4af2ebe198e51f30f52384487",
        "c53d17ab89d201415af320ec5eafb3ac0c647495544eeec38437344e2ce6a553",
        "ac88cb61fb0d11cf08e11cf095624dcbd39819f5e590e88a3162ae3a20fef283",
        "966198f5286d51e5496ae324e6a53173be741dad467855700093cae8dd04d620",
        "88492f3c4f50dd0359269dd859ed0b31a430ac5da64b1e42c159a3b41a4e1d14",
        "35cadeb46163b0383c21429ffd672a8c5c9ae47ae14d8b17f48dfa56258a37fc",
        "c7b3ff5819403f486fab57661b057fadfcffbdb8c29cf09aeed2d0902ae94674",
        "12be955172a5829bff1ff07f1ad38a86b4db4cac68bc13974fb8d672d41035f7",
        "51c6f6f4d377d5829f4fb7134c4846641da8bcc3e3ceca475e1af55b72d9b9a8",
        "49c9bb77a56e977738286d583a4d6523b336839465d004f2439dc06b09d07c08",
        "413a4aa3e4903f59faeb45e8023bc1eae3d7a4a27b2fc38e44af2afba9c88dc4",
        "3702a7c17b97557958c0b5910345cd9fabae3c84116137bcd9fa41d21e703605",
        "d9322087da8612f7a3ce1b1c25229965a21eaffb997cba846fdb8893344996df",
        "ef1f8b53d1638639f1e89d0e1bd3fa28a0d07078cc05f6dfc9cfdb7aa2dcdc7d",
        "7260ffc88a4737aa35de1e616453b46c1cdb03ce643c26774ef3ea1d26b88b6a",
        "14cce0ec63a6669169da51414fedb022cb915d2c06ef319118d10ec750bf5eaf",
        "ca48bc7622682cfbe8e36231d4f787b2e4ebaf88b21de63a57e22eb4e8d79f27",
        "71417319c23383ce1e2ebf7297a51625ef4ecae85e2766a2f5a3110230fc5c92",
        "1db0ba55836d0aab8e3ab20fb17991b9e5b452cfa075379c8d76f5d6831084ea",
        "7ebc54a241d4403cda432880a3f2ffc1e1cb5d3bd3982db98c57d204b66f3d8a",
        "07cf7254a70cf2b6b2adca05dbeb72eb8b9a19cfd760d74ee0a276049a537d9b",
        "9728f2cd9d8aac65836e66e9708f0b080321ab775825099532291732f2a0c428",
        "59f5526369bd1885f69631eb5d289ecca957b3f8b203f82a311c52006c53086a",
        "9904ebffa997cde73c2f56681e4de99e574d37d749394f51cd101e61c122d4cd",
        "d03f68efa26bc341c2f7d0986e52a6436ec2ddbe4fd5adf2c35f575095139c1d",
    ];
    let kernel = common::kernel_with_catalog();
    let log = kernel.fact_log();
    let actual: Vec<String> = log
        .facts()
        .iter()
        .map(|f| f.hash().unwrap().to_hex())
        .collect();
    assert_eq!(actual, CHAIN);
    assert_eq!(log.head().to_hex(), CHAIN[27]);
}
