//! Reading a JSON body that must be an object.

use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};

/// A `T` read from a JSON object and from nothing else.
///
/// serde also reads a struct from an array of its values in order, such as
/// `[3,"text"]`. Nobody sends that, and swapping two fields would change what
/// it means, so every route that takes a body reads it through this. It is a
/// type, not a check before the parser, so that it also works inside axum's
/// `Json`, which keeps its own answers for a bad body.
// Book ch. 10 (generics) and ch. 5 (the newtype pattern): one wrapper for
// every body type, which adds a rule and no data.
#[derive(Debug)]
pub(crate) struct Object<T>(pub T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

/// What serde calls with the value it found. Only `visit_map` is written, and
/// serde's own version of every other method refuses the value.
// Book ch. 10 (default implementations). `PhantomData` stands for a `T` that
// this struct names but does not have yet.
struct ObjectVisitor<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
    type Value = Object<T>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, fields: A) -> Result<Object<T>, A::Error> {
        T::deserialize(MapAccessDeserializer::new(fields)).map(Object)
    }
}
