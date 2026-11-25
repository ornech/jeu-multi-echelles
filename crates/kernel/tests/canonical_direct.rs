//! Direct canonicalization (`specs/noyau/canonicalisation-directe.md`):
//! CD-T01, CD-T02, CD-T04, CD-T05, CD-T06. The oracle is the tree-based path
//! (`to_value` then `Value::to_bytes`), kept for this purpose only (CD-I5).
//! CD-T03 (frozen reference) is in `canonical_reference.rs`, CD-T07 in
//! `crates/g1_bench/tests/canonical_alloc.rs`.

mod common;

use kernel::{CanonicalError, Value, to_canonical_bytes, to_value};
use serde::ser::{Error as _, Serialize, SerializeMap, SerializeStruct, Serializer};
use std::collections::BTreeMap;

fn oracle<T: Serialize + ?Sized>(v: &T) -> Result<Vec<u8>, CanonicalError> {
    Ok(to_value(v)?.to_bytes())
}

/// Same input, same result: bytes or error.
fn assert_same<T: Serialize + ?Sized>(v: &T) {
    assert_eq!(to_canonical_bytes(v), oracle(v));
}

/// Deterministic pseudo-random numbers (splitmix64), local to the tests.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// A serializable value covering every shape the canonical format knows.
#[derive(Clone, Debug)]
enum Tree {
    Unit,
    Bool(bool),
    Int(i64),
    Uint(u64),
    Str(String),
    Opt(Option<Box<Tree>>),
    Seq(Vec<Tree>),
    /// Entries are emitted in this order, whatever the key order.
    Map(Vec<(String, Tree)>),
    Newtype(Box<Tree>),
    Tuple(Vec<Tree>),
    Struct(Vec<Tree>),
    UnitVariant,
    NewtypeVariant(Box<Tree>),
    TupleVariant(Vec<Tree>),
    StructVariant(Vec<Tree>),
}

const FIELDS: [&str; 4] = ["zz", "a", "m", "Éa"];

impl Serialize for Tree {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{
            SerializeSeq, SerializeStructVariant, SerializeTuple, SerializeTupleVariant,
        };
        match self {
            Tree::Unit => s.serialize_unit(),
            Tree::Bool(b) => s.serialize_bool(*b),
            Tree::Int(i) => s.serialize_i64(*i),
            Tree::Uint(u) => s.serialize_u64(*u),
            Tree::Str(t) => s.serialize_str(t),
            Tree::Opt(None) => s.serialize_none(),
            Tree::Opt(Some(t)) => s.serialize_some(t),
            Tree::Seq(v) => {
                let mut q = s.serialize_seq(Some(v.len()))?;
                for t in v {
                    q.serialize_element(t)?;
                }
                q.end()
            }
            Tree::Map(m) => {
                let mut q = s.serialize_map(Some(m.len()))?;
                for (k, t) in m {
                    q.serialize_entry(k, t)?;
                }
                q.end()
            }
            Tree::Newtype(t) => s.serialize_newtype_struct("N", t),
            Tree::Tuple(v) => {
                let mut q = s.serialize_tuple(v.len())?;
                for t in v {
                    q.serialize_element(t)?;
                }
                q.end()
            }
            Tree::Struct(v) => {
                let mut q = s.serialize_struct("S", v.len())?;
                for (name, t) in FIELDS.iter().zip(v) {
                    q.serialize_field(name, t)?;
                }
                q.end()
            }
            Tree::UnitVariant => s.serialize_unit_variant("E", 0, "Unit"),
            Tree::NewtypeVariant(t) => s.serialize_newtype_variant("E", 1, "Newtype", t),
            Tree::TupleVariant(v) => {
                let mut q = s.serialize_tuple_variant("E", 2, "Tuple", v.len())?;
                for t in v {
                    q.serialize_field(t)?;
                }
                q.end()
            }
            Tree::StructVariant(v) => {
                let mut q = s.serialize_struct_variant("E", 3, "Struct", v.len())?;
                for (name, t) in FIELDS.iter().zip(v) {
                    q.serialize_field(name, t)?;
                }
                q.end()
            }
        }
    }
}

const ALPHABET: [&str; 14] = [
    "a", "Z", "é", "€", "😀", "\"", "\\", "\n", "\t", "\u{8}", "\u{1f}", "\u{7f}", " ", "",
];

fn random_string(rng: &mut Rng) -> String {
    (0..rng.below(5))
        .map(|_| ALPHABET[rng.below(ALPHABET.len() as u64) as usize])
        .collect()
}

fn random_tree(rng: &mut Rng, depth: u32) -> Tree {
    let kinds = if depth == 0 { 6 } else { 15 };
    let many = |rng: &mut Rng, max: u64| -> Vec<Tree> {
        (0..rng.below(max))
            .map(|_| random_tree(rng, depth - 1))
            .collect()
    };
    match rng.below(kinds) {
        0 => Tree::Unit,
        1 => Tree::Bool(rng.below(2) == 0),
        2 => Tree::Int(rng.next() as i64),
        3 => Tree::Uint(rng.next()),
        4 => Tree::Str(random_string(rng)),
        5 => Tree::Opt(None),
        6 => Tree::Opt(Some(Box::new(random_tree(rng, depth - 1)))),
        7 => Tree::Seq(many(rng, 4)),
        8 => {
            let mut keys = std::collections::BTreeSet::new();
            while keys.len() < rng.below(5) as usize {
                keys.insert(random_string(rng));
            }
            Tree::Map(
                keys.into_iter()
                    .map(|k| (k, random_tree(rng, depth - 1)))
                    .collect(),
            )
        }
        9 => Tree::Newtype(Box::new(random_tree(rng, depth - 1))),
        10 => Tree::Tuple(many(rng, 3)),
        11 => Tree::Struct(
            (0..FIELDS.len())
                .map(|_| random_tree(rng, depth - 1))
                .collect(),
        ),
        12 => Tree::UnitVariant,
        13 => Tree::NewtypeVariant(Box::new(random_tree(rng, depth - 1))),
        _ => match rng.below(2) {
            0 => Tree::TupleVariant(many(rng, 3)),
            _ => Tree::StructVariant(
                (0..FIELDS.len())
                    .map(|_| random_tree(rng, depth - 1))
                    .collect(),
            ),
        },
    }
}

/// The same tree with every map's entries emitted in another order.
fn shuffled(tree: &Tree, rng: &mut Rng) -> Tree {
    let sub = |v: &Vec<Tree>, rng: &mut Rng| v.iter().map(|t| shuffled(t, rng)).collect::<Vec<_>>();
    let boxed = |t: &Tree, rng: &mut Rng| Box::new(shuffled(t, rng));
    match tree {
        Tree::Opt(Some(t)) => Tree::Opt(Some(boxed(t, rng))),
        Tree::Seq(v) => Tree::Seq(sub(v, rng)),
        Tree::Map(m) => {
            let mut entries: Vec<(String, Tree)> = m
                .iter()
                .map(|(k, t)| (k.clone(), shuffled(t, rng)))
                .collect();
            for i in (1..entries.len()).rev() {
                entries.swap(i, rng.below(i as u64 + 1) as usize);
            }
            Tree::Map(entries)
        }
        Tree::Newtype(t) => Tree::Newtype(boxed(t, rng)),
        Tree::Tuple(v) => Tree::Tuple(sub(v, rng)),
        Tree::Struct(v) => Tree::Struct(sub(v, rng)),
        Tree::NewtypeVariant(t) => Tree::NewtypeVariant(boxed(t, rng)),
        Tree::TupleVariant(v) => Tree::TupleVariant(sub(v, rng)),
        Tree::StructVariant(v) => Tree::StructVariant(sub(v, rng)),
        other => other.clone(),
    }
}

#[test]
fn cd_t01_direct_bytes_equal_the_oracle_on_many_values() {
    for seed in 0..300 {
        let mut rng = Rng(seed);
        let tree = random_tree(&mut rng, 4);
        assert_eq!(
            to_canonical_bytes(&tree),
            oracle(&tree),
            "seed {seed}: {tree:?}"
        );
        assert!(to_canonical_bytes(&tree).is_ok(), "seed {seed}");
    }
}

#[test]
fn cd_t01_the_facts_of_the_test_catalogue_equal_the_oracle() {
    let kernel = common::kernel_with_catalog();
    let mut checked = 0;
    for fact in kernel.fact_log().facts() {
        let mut object = BTreeMap::new();
        let mut put = |k: &str, v: Value| {
            object.insert(k.to_string(), v);
        };
        put("envelope_version", Value::Int(1));
        put("id", Value::Str(fact.id().to_string()));
        put("type", Value::Str(fact.fact_type().to_string()));
        put(
            "type_version",
            Value::Int(fact.payload().type_version().into()),
        );
        put(
            "kind",
            Value::Str(fact.payload().kind().as_str().to_string()),
        );
        put("tick", Value::Int(fact.tick().into()));
        put("sequence", Value::Int(fact.sequence().into()));
        put(
            "executor",
            fact.executor()
                .map_or(Value::Null, |e| Value::Int(e.0.into())),
        );
        put(
            "causation_id",
            fact.causation()
                .map_or(Value::Null, |c| Value::Str(c.to_string())),
        );
        put(
            "produced_by",
            fact.produced_by()
                .map_or(Value::Null, |c| Value::Str(c.to_string())),
        );
        put("prev_hash", Value::Str(fact.prev_hash().to_hex()));
        put("payload", to_value(fact.payload()).unwrap());
        assert_eq!(
            fact.canonical_bytes().unwrap(),
            Value::Object(object).to_bytes(),
            "{}",
            fact.id()
        );
        checked += 1;
    }
    assert!(checked >= 20, "the catalogue must exercise many fact types");
}

#[test]
fn cd_t02_the_emission_order_of_keys_does_not_change_the_bytes() {
    for seed in 0..300 {
        let mut rng = Rng(seed);
        let tree = random_tree(&mut rng, 4);
        let permuted = shuffled(&tree, &mut Rng(seed + 1000));
        let bytes = to_canonical_bytes(&tree).unwrap();
        assert_eq!(to_canonical_bytes(&permuted).unwrap(), bytes, "seed {seed}");
        assert_eq!(oracle(&permuted).unwrap(), bytes, "seed {seed}");
    }
}

/// Emits `Serialize` calls the canonical format refuses.
enum Bad {
    Float,
    Float32,
    Bytes,
    Wide,
    WideUnsigned,
    IntKey,
    Custom,
}

impl Serialize for Bad {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Bad::Float => s.serialize_f64(1.5),
            Bad::Float32 => s.serialize_f32(1.5),
            Bad::Bytes => s.serialize_bytes(&[1, 2]),
            Bad::Wide => s.serialize_i128(1),
            Bad::WideUnsigned => s.serialize_u128(1),
            Bad::IntKey => {
                let mut m = s.serialize_map(Some(1))?;
                m.serialize_entry(&1u32, &2u32)?;
                m.end()
            }
            Bad::Custom => Err(S::Error::custom("refused by the type")),
        }
    }
}

#[derive(serde::Serialize)]
struct Holder<'a> {
    ok: u8,
    deep: Vec<Option<(u8, &'a Bad)>>,
}

#[test]
fn cd_t04_refusals_are_those_of_the_oracle_at_any_depth() {
    let cases = [
        (Bad::Float, CanonicalError::Float),
        (Bad::Float32, CanonicalError::Float),
        (Bad::Bytes, CanonicalError::Unsupported),
        (Bad::IntKey, CanonicalError::Unsupported),
    ];
    for (bad, expected) in &cases {
        assert_eq!(to_canonical_bytes(bad), Err(expected.clone()));
        assert_same(bad);
        let holder = Holder {
            ok: 1,
            deep: vec![None, Some((2, bad))],
        };
        assert_eq!(to_canonical_bytes(&holder), Err(expected.clone()));
        assert_same(&holder);
        let mut map = BTreeMap::new();
        map.insert(
            "k".to_string(),
            vec![Some(Tree::Newtype(Box::new(Tree::Unit)))],
        );
        assert_same(&map);
    }
    for bad in [Bad::Wide, Bad::WideUnsigned, Bad::Custom] {
        assert!(matches!(
            to_canonical_bytes(&bad),
            Err(CanonicalError::Custom(_))
        ));
        assert_same(&bad);
        assert_same(&Holder {
            ok: 1,
            deep: vec![Some((2, &bad))],
        });
    }
}

/// A map that emits the same key twice.
struct Duplicated(&'static str);

impl Serialize for Duplicated {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(2))?;
        m.serialize_entry(self.0, &1u8)?;
        m.serialize_entry("other", &2u8)?;
        m.serialize_entry(self.0, &3u8)?;
        m.end()
    }
}

#[test]
fn cd_t06_a_duplicated_key_is_refused_like_the_oracle() {
    for key in ["k", "", "é"] {
        let v = Duplicated(key);
        assert!(
            matches!(to_canonical_bytes(&v), Err(CanonicalError::Custom(m)) if m == format!("duplicate key {key}"))
        );
        assert_same(&v);
    }
    assert_same(&Tree::Seq(vec![Tree::Map(vec![("a".into(), Tree::Unit)])]));
}

#[test]
fn cd_t05_edge_cases_equal_the_oracle() {
    let strings = [
        "",
        "\"",
        "\\",
        "\u{0}",
        "\u{1f}",
        "\u{20}",
        "\u{7f}",
        "\u{80}",
        "é",
        "€",
        "😀",
        "\n\r\t\u{8}\u{c}",
    ];
    for s in strings {
        assert_same(s);
        assert_same(&Tree::Map(vec![(s.to_string(), Tree::Str(s.to_string()))]));
    }
    assert_same(&[0u8; 0]);
    assert_same(&BTreeMap::<String, u8>::new());
    assert_same(&(u64::MAX, i64::MIN, i8::MIN, u8::MAX, true, false));
    assert_same(&Tree::UnitVariant);
    assert_same(&Tree::NewtypeVariant(Box::new(Tree::UnitVariant)));
    assert_same(&Tree::TupleVariant(vec![]));
    assert_same(&Tree::StructVariant(vec![
        Tree::Unit,
        Tree::Unit,
        Tree::Unit,
        Tree::Unit,
    ]));
    assert_same(&Tree::Struct(vec![
        Tree::Int(-1),
        Tree::Uint(1),
        Tree::Unit,
        Tree::Opt(None),
    ]));
}
