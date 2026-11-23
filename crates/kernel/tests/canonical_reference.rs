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
        "c790498f5122dc62bd422d57600266365bfb7622c3df885d7ba8fe43a163b199",
        "1bb0c8b3a936483d9ba0fdd6c4ef28af5d951f9301474eb0ec8c86f848b37460",
        "4f4086df912bbebfd326e5b05742e440b495f23aa73898a183057af3bf957c73",
        "6e38d5e5a3837e137aaa05c8a19cb57254b1ef917dee4f62350f14068862ab69",
        "8bf3b63d2e0de39a40aab757b31a9fbc58144513628649ae3dbdb49b1e454bc6",
        "5eafcce636467ec972a271edbb566f64b58d25404e8338972d0d2d79ed7d912c",
        "c5812682cb748544ab5fbc99be66eef26f7f4516abac840645bf31a6303f9847",
        "61e56dbac2c99deee27717c764599e8fc3e3cd19ec5cd37ad0aa9645a08f8261",
        "aea26ce9cf265fc8b21ac6bf350053b07dbe400343c59b3a57955619af953780",
        "cfdf8828d648314c98d34cf3f457c0e326ca1c8b9714922771587487e63747e2",
        "2a05bd778ef0708673ac679563c1f43456b765a715c7f928321c4a3e5da033e7",
        "c931f25116bb59048377e8ef6eae8cf00d658d84b9da2b473eb1fc8808d8d69e",
        "b682e3890487b64d8a23be3805329e8dc502d618cae39523e6a7a818fa6a43af",
        "0670575a144c7329ad580c45bab2b2072b27cda468ac993e2b4c6966c12bdf17",
        "820adcdff1807f8227df7649ea832c28fca7ea7aa51386e34ddcc97d29d5a747",
        "a02dc12477f6122b61d0de25d7545aa1afe134bde99bdf6384bc2fee0f7d068d",
        "6e158ab44113cde3e529146025f60b6147311963769c09a9b87c87af2c2f1301",
        "bcccdc5bb784041950a8c11d6faa0cc2d33d4463144a161d45319c853e125079",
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
