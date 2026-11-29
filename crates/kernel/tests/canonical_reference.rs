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
        "c1b10fd3d01edbca071b3bd9ffa253745a83cb4e3b0898292f3f9012a8461fc9",
        "76fd3dd9b3853717cdbc772f598a9db78c16100123656ab3d18f72ef7e71f609",
        "14c8821bc70143a2eb5a4938b5f02e23e23e59e04a0fbdb5a1e70a3b4fb5fb7c",
        "87e99fd172544edda338596cd6324cd1c504d43cee21010f874a87a57f8bb6d1",
        "5f86127fda272728b93b6b11ad7aea25a311d0930b03459d59036c28169380fa",
        "25bd5e85644b0424442422dca9c214ca55be7df3f6a7c8b84d52d3b0822d51c8",
        "14a8fb02dbf882a83b55e9001d7619722313b038b78d8079339ad60fb59f71a0",
        "f7ddf387ee20b5383fc6ceb1ba39d8b59e9e1c6d2abe0ae9dc9d918797d30b85",
        "b68f924c62ee98e55b5bc4b2f273c46b13d95a41fa39030e382f50a735c6ac1b",
        "9565256fdb8680a4a0fa81c4c475271b394bb5b4491532fed30fcc1dfba11380",
        "adf6f79cac10202118d40356de80bcdf19a6ea411f5a14f6520f529f7c80615f",
        "eeffcfa8317a0345f2940c307c5acaccb5252a6e541a150376eda770bc384c1a",
        "1d8bbe9cb90c12adac20f37c4b96f3d2e07ffc1e2176df5cac8f7cc5c181383a",
        "1c9e42a38a193dfcbdec915eb6743834f0b337bf912ac3b021c8f21609629cd7",
        "522ea6af4f82861e696167b664e32efae8d48cb61e2b6fefe32b1105904ec381",
        "8aa3507002542fb77522d149cdd51b695ce6379db1e655b1b77e413e0eb78f1b",
        "f1998120dc5e4cabc40e1d56d635d209d58a81ae23109660e15ff2ade4ac752d",
        "11811452af17b049d5f87128235a521fc53c8765eb431eacf06b063c830e131d",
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
