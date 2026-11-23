//! Canonical JSON (`specs/noyau/journal-et-instantanes.md`, JI-I3).
//!
//! UTF-8, keys sorted by byte order, no superfluous whitespace, integers only:
//! a float, a byte string or a non-string key is refused, never rounded. The
//! same value always gives the same bytes, whatever the order in which its
//! keys were produced.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use serde::Serialize;
use serde::ser;

/// Why a value has no canonical form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanonicalError {
    /// A floating-point number: forbidden (integers only).
    Float,
    /// Bytes or a non-string map key: not part of the canonical format.
    Unsupported,
    /// Error reported by the serialized type itself.
    Custom(String),
}

impl fmt::Display for CanonicalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CanonicalError::Float => f.write_str("floating-point number"),
            CanonicalError::Unsupported => f.write_str("unsupported value"),
            CanonicalError::Custom(m) => f.write_str(m),
        }
    }
}

impl core::error::Error for CanonicalError {}

impl ser::Error for CanonicalError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        CanonicalError::Custom(msg.to_string())
    }
}

/// A JSON value restricted to the canonical subset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i128),
    Str(String),
    Array(Vec<Value>),
    /// A `BTreeMap` sorts the keys by byte order: the canonical order.
    Object(BTreeMap<String, Value>),
}

impl Value {
    /// Canonical bytes of the value.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = String::new();
        self.write(&mut out);
        out.into_bytes()
    }

    fn write(&self, out: &mut String) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(true) => out.push_str("true"),
            Value::Bool(false) => out.push_str("false"),
            Value::Int(i) => out.push_str(&i.to_string()),
            Value::Str(s) => write_string(s, out),
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Value::Object(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_string(k, out);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str("\\u00");
                for nibble in [(c as u32) >> 4, (c as u32) & 0xf] {
                    out.push(char::from_digit(nibble, 16).expect("a nibble is a hex digit"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Converts any serializable value to a canonical `Value`.
pub fn to_value<T: Serialize + ?Sized>(value: &T) -> Result<Value, CanonicalError> {
    value.serialize(ValueSerializer)
}

/// Canonical bytes of any serializable value.
pub fn to_canonical_bytes<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, CanonicalError> {
    Ok(to_value(value)?.to_bytes())
}

struct ValueSerializer;

struct SeqBuilder {
    items: Vec<Value>,
    /// For a tuple variant: the variant name wrapping the array.
    variant: Option<&'static str>,
}

struct MapBuilder {
    map: BTreeMap<String, Value>,
    key: Option<String>,
    variant: Option<&'static str>,
}

fn wrap(variant: Option<&'static str>, inner: Value) -> Value {
    match variant {
        Some(name) => {
            let mut m = BTreeMap::new();
            m.insert(String::from(name), inner);
            Value::Object(m)
        }
        None => inner,
    }
}

impl ser::Serializer for ValueSerializer {
    type Ok = Value;
    type Error = CanonicalError;
    type SerializeSeq = SeqBuilder;
    type SerializeTuple = SeqBuilder;
    type SerializeTupleStruct = SeqBuilder;
    type SerializeTupleVariant = SeqBuilder;
    type SerializeMap = MapBuilder;
    type SerializeStruct = MapBuilder;
    type SerializeStructVariant = MapBuilder;

    fn serialize_bool(self, v: bool) -> Result<Value, CanonicalError> {
        Ok(Value::Bool(v))
    }
    fn serialize_i8(self, v: i8) -> Result<Value, CanonicalError> {
        Ok(Value::Int(v.into()))
    }
    fn serialize_i16(self, v: i16) -> Result<Value, CanonicalError> {
        Ok(Value::Int(v.into()))
    }
    fn serialize_i32(self, v: i32) -> Result<Value, CanonicalError> {
        Ok(Value::Int(v.into()))
    }
    fn serialize_i64(self, v: i64) -> Result<Value, CanonicalError> {
        Ok(Value::Int(v.into()))
    }
    fn serialize_u8(self, v: u8) -> Result<Value, CanonicalError> {
        Ok(Value::Int(v.into()))
    }
    fn serialize_u16(self, v: u16) -> Result<Value, CanonicalError> {
        Ok(Value::Int(v.into()))
    }
    fn serialize_u32(self, v: u32) -> Result<Value, CanonicalError> {
        Ok(Value::Int(v.into()))
    }
    fn serialize_u64(self, v: u64) -> Result<Value, CanonicalError> {
        Ok(Value::Int(v.into()))
    }
    fn serialize_f32(self, _: f32) -> Result<Value, CanonicalError> {
        Err(CanonicalError::Float)
    }
    fn serialize_f64(self, _: f64) -> Result<Value, CanonicalError> {
        Err(CanonicalError::Float)
    }
    fn serialize_char(self, v: char) -> Result<Value, CanonicalError> {
        Ok(Value::Str(v.to_string()))
    }
    fn serialize_str(self, v: &str) -> Result<Value, CanonicalError> {
        Ok(Value::Str(String::from(v)))
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<Value, CanonicalError> {
        Err(CanonicalError::Unsupported)
    }
    fn serialize_none(self) -> Result<Value, CanonicalError> {
        Ok(Value::Null)
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Value, CanonicalError> {
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<Value, CanonicalError> {
        Ok(Value::Null)
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<Value, CanonicalError> {
        Ok(Value::Null)
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
    ) -> Result<Value, CanonicalError> {
        Ok(Value::Str(String::from(variant)))
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        v: &T,
    ) -> Result<Value, CanonicalError> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        v: &T,
    ) -> Result<Value, CanonicalError> {
        Ok(wrap(Some(variant), v.serialize(self)?))
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<SeqBuilder, CanonicalError> {
        Ok(SeqBuilder {
            items: Vec::with_capacity(len.unwrap_or(0)),
            variant: None,
        })
    }
    fn serialize_tuple(self, len: usize) -> Result<SeqBuilder, CanonicalError> {
        self.serialize_seq(Some(len))
    }
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        len: usize,
    ) -> Result<SeqBuilder, CanonicalError> {
        self.serialize_seq(Some(len))
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<SeqBuilder, CanonicalError> {
        Ok(SeqBuilder {
            items: Vec::with_capacity(len),
            variant: Some(variant),
        })
    }
    fn serialize_map(self, _: Option<usize>) -> Result<MapBuilder, CanonicalError> {
        Ok(MapBuilder {
            map: BTreeMap::new(),
            key: None,
            variant: None,
        })
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<MapBuilder, CanonicalError> {
        self.serialize_map(None)
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<MapBuilder, CanonicalError> {
        Ok(MapBuilder {
            map: BTreeMap::new(),
            key: None,
            variant: Some(variant),
        })
    }
}

impl SeqBuilder {
    fn push<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), CanonicalError> {
        self.items.push(to_value(v)?);
        Ok(())
    }
    fn finish(self) -> Result<Value, CanonicalError> {
        Ok(wrap(self.variant, Value::Array(self.items)))
    }
}

impl ser::SerializeSeq for SeqBuilder {
    type Ok = Value;
    type Error = CanonicalError;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), CanonicalError> {
        self.push(v)
    }
    fn end(self) -> Result<Value, CanonicalError> {
        self.finish()
    }
}

impl ser::SerializeTuple for SeqBuilder {
    type Ok = Value;
    type Error = CanonicalError;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), CanonicalError> {
        self.push(v)
    }
    fn end(self) -> Result<Value, CanonicalError> {
        self.finish()
    }
}

impl ser::SerializeTupleStruct for SeqBuilder {
    type Ok = Value;
    type Error = CanonicalError;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), CanonicalError> {
        self.push(v)
    }
    fn end(self) -> Result<Value, CanonicalError> {
        self.finish()
    }
}

impl ser::SerializeTupleVariant for SeqBuilder {
    type Ok = Value;
    type Error = CanonicalError;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), CanonicalError> {
        self.push(v)
    }
    fn end(self) -> Result<Value, CanonicalError> {
        self.finish()
    }
}

impl MapBuilder {
    fn insert(&mut self, key: String, v: Value) -> Result<(), CanonicalError> {
        // A duplicated key would make the output depend on the insertion order.
        if self.map.insert(key.clone(), v).is_some() {
            return Err(CanonicalError::Custom(alloc::format!(
                "duplicate key {key}"
            )));
        }
        Ok(())
    }
    fn finish(self) -> Result<Value, CanonicalError> {
        Ok(wrap(self.variant, Value::Object(self.map)))
    }
}

impl ser::SerializeMap for MapBuilder {
    type Ok = Value;
    type Error = CanonicalError;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<(), CanonicalError> {
        match to_value(k)? {
            Value::Str(s) => {
                self.key = Some(s);
                Ok(())
            }
            _ => Err(CanonicalError::Unsupported),
        }
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), CanonicalError> {
        let key = self.key.take().ok_or(CanonicalError::Unsupported)?;
        self.insert(key, to_value(v)?)
    }
    fn end(self) -> Result<Value, CanonicalError> {
        self.finish()
    }
}

impl ser::SerializeStruct for MapBuilder {
    type Ok = Value;
    type Error = CanonicalError;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), CanonicalError> {
        self.insert(String::from(key), to_value(v)?)
    }
    fn end(self) -> Result<Value, CanonicalError> {
        self.finish()
    }
}

impl ser::SerializeStructVariant for MapBuilder {
    type Ok = Value;
    type Error = CanonicalError;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), CanonicalError> {
        self.insert(String::from(key), to_value(v)?)
    }
    fn end(self) -> Result<Value, CanonicalError> {
        self.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::philox4x64_10;
    use alloc::vec;

    fn sample(seed: u64, i: u64) -> u64 {
        philox4x64_10([i, 0, 0, 0], [seed, 0])[0]
    }

    fn text(bytes: Vec<u8>) -> String {
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn keys_are_sorted_with_no_whitespace() {
        let mut m = BTreeMap::new();
        m.insert(String::from("b"), Value::Int(2));
        m.insert(
            String::from("a"),
            Value::Array(vec![Value::Null, Value::Bool(true)]),
        );
        m.insert(String::from("B"), Value::Int(-1));
        assert_eq!(
            text(Value::Object(m).to_bytes()),
            r#"{"B":-1,"a":[null,true],"b":2}"#
        );
    }

    #[test]
    fn strings_are_escaped_and_utf8_is_kept() {
        let v = Value::Str(String::from("a\"b\\c\n\u{1}é"));
        assert_eq!(text(v.to_bytes()), "\"a\\\"b\\\\c\\n\\u0001é\"");
    }

    #[test]
    fn integers_keep_their_full_range() {
        assert_eq!(
            text(to_canonical_bytes(&u64::MAX).unwrap()),
            "18446744073709551615"
        );
        assert_eq!(
            text(to_canonical_bytes(&i64::MIN).unwrap()),
            "-9223372036854775808"
        );
    }

    #[test]
    fn floats_are_refused() {
        assert_eq!(to_canonical_bytes(&1.5f64), Err(CanonicalError::Float));
        assert_eq!(to_canonical_bytes(&[1.0f32]), Err(CanonicalError::Float));
    }

    // JI-T01
    #[test]
    fn key_order_of_the_input_never_changes_the_bytes() {
        for seed in 0..20u64 {
            for round in 0..50u64 {
                let n = 2 + sample(seed, round) % 12;
                let pairs: Vec<(String, i128)> = (0..n)
                    .map(|i| {
                        let k = sample(seed, round * 100 + i) % 1_000;
                        (alloc::format!("k{k}"), k as i128)
                    })
                    .collect();
                let build = |order: &[usize]| {
                    let mut m = BTreeMap::new();
                    for &i in order {
                        m.insert(pairs[i].0.clone(), Value::Int(pairs[i].1));
                    }
                    Value::Object(m).to_bytes()
                };
                let forward: Vec<usize> = (0..pairs.len()).collect();
                let mut permuted = forward.clone();
                for i in (1..permuted.len()).rev() {
                    let j = (sample(seed, round * 7 + i as u64) % (i as u64 + 1)) as usize;
                    permuted.swap(i, j);
                }
                // The value of a key is a function of the key: any order
                // of insertion gives the same object.
                assert_eq!(build(&forward), build(&permuted));
            }
        }
    }

    #[test]
    fn serde_structs_are_sorted_and_enums_use_their_names() {
        #[derive(Serialize)]
        struct S {
            z: u8,
            a: Option<u8>,
            e: E,
        }
        #[derive(Serialize)]
        enum E {
            Unit,
            Struct { y: u8, x: u8 },
        }
        assert_eq!(
            text(
                to_canonical_bytes(&S {
                    z: 1,
                    a: None,
                    e: E::Unit
                })
                .unwrap()
            ),
            r#"{"a":null,"e":"Unit","z":1}"#
        );
        assert_eq!(
            text(to_canonical_bytes(&E::Struct { y: 1, x: 2 }).unwrap()),
            r#"{"Struct":{"x":2,"y":1}}"#
        );
    }
}
