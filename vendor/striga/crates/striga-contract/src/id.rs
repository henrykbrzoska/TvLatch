//! `Id<T>` — a resource identifier that will not substitute for another
//! resource's identifier.
//!
//! The type lives here rather than being emitted by `#[striga::resource]`,
//! for two reasons the compiler finds first:
//!
//! 1. a macro that defines `Id<T>` in its own expansion defines **one `Id` per
//!    module**, so `Note.notebook: Id<Notebook>` inside `resources::note`
//!    refers to a different type than the `Notebook` it names, and two
//!    resources declared in one file collide outright;
//! 2. one definition is also the only way the trait impls below stay in one
//!    place — and they have to be hand-written, because `derive` would put a
//!    `T: Clone + Serialize + …` bound on a parameter that is never stored.
//!
//! On the wire an identifier is a string, exactly as in the generated
//! TypeScript (`Id<'Note'> = string & { __resource: 'Note' }`): the brand
//! exists in the type system only, so nothing has to be revived after
//! `JSON.parse`.

use std::borrow::Cow;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The identifier of resource `T`.
///
/// `PhantomData<fn() -> T>` rather than `PhantomData<T>`: the marker has to
/// carry the brand without also inheriting `T`'s auto traits, or an `Id` would
/// stop being `Send` as soon as some resource held something that is not.
pub struct Id<T> {
    value: String,
    marker: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            marker: PhantomData,
        }
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }

    pub fn into_string(self) -> String {
        self.value
    }

    /// Reinterprets the identifier as belonging to another resource.
    ///
    /// Spelled out rather than available through `From`, because dropping the
    /// brand is the one thing this type exists to prevent: it has to be
    /// visible in review.
    pub fn cast<U>(self) -> Id<U> {
        Id::new(self.value)
    }
}

// ── hand-written impls ───────────────────────────────────────────────────────
//
// Every one of these would, as a `derive`, demand the bound from `T`, which is
// a resource type and not an identifier.

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        Self::new(self.value.clone())
    }
}

impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id({:?})", self.value)
    }
}

impl<T> fmt::Display for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> Eq for Id<T> {}

impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Id<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.value.cmp(&other.value)
    }
}

impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl<T> Default for Id<T> {
    fn default() -> Self {
        Self::new(String::new())
    }
}

impl<T> From<String> for Id<T> {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl<T> From<&str> for Id<T> {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl<T> FromStr for Id<T> {
    type Err = std::convert::Infallible;

    fn from_str(raw: &str) -> std::result::Result<Self, Self::Err> {
        Ok(Self::new(raw))
    }
}

impl<T> AsRef<str> for Id<T> {
    fn as_ref(&self) -> &str {
        &self.value
    }
}

/// Serialized as the bare string — the same shape the TypeScript brand has.
impl<T> Serialize for Id<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.value.serialize(serializer)
    }
}

impl<'de, T> Deserialize<'de> for Id<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::new)
    }
}

/// A string in the schema, inlined.
///
/// Inlined deliberately: a `$ref` to `Id` would name one definition for every
/// `T`, and the consumers of this schema (MCP tool arguments, the Signal Forms
/// schema) want the string, not an indirection.
impl<T> JsonSchema for Id<T> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Id")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("striga::Id")
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        String::json_schema(generator)
    }
}

/// A string in the OpenAPI document as well, so the HTTP surface describes
/// the same wire format as the schema and the TypeScript.
///
/// Implemented through `utoipa::__dev::ComposeSchema` rather than
/// `PartialSchema`, because utoipa 6 has a blanket
/// `impl<T: ComposeSchema> PartialSchema for T` and implementing the latter
/// directly would conflict with it. `__dev` is utoipa's hidden module: the
/// derive generates these impls, and a hand-written generic newtype has to go
/// the same way. Worth knowing when utoipa next changes major version — this
/// is the one place in Striga that touches a `#[doc(hidden)]` API.
impl<T> utoipa::__dev::ComposeSchema for Id<T> {
    fn compose(
        _generics: Vec<utoipa::openapi::RefOr<utoipa::openapi::schema::Schema>>,
    ) -> utoipa::openapi::RefOr<utoipa::openapi::schema::Schema> {
        <String as utoipa::PartialSchema>::schema()
    }
}

impl<T> utoipa::ToSchema for Id<T> {
    /// `Id` rather than the default (which derives a name from the type and
    /// would make `Id<Note>` and `Id<Notebook>` collide in the document).
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("Id")
    }
}

/// A string in the TypeScript export too, so `specta` and
/// `codegen::typescript` describe the same wire format.
impl<T> specta::Type for Id<T> {
    fn definition(types: &mut specta::Types) -> specta::datatype::DataType {
        <String as specta::Type>::definition(types)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Note;
    struct Notebook;

    #[test]
    fn an_identifier_is_a_bare_string_on_the_wire() {
        let id: Id<Note> = Id::new("abc");
        assert_eq!(serde_json::to_string(&id).unwrap(), "\"abc\"");
        let back: Id<Note> = serde_json::from_str("\"abc\"").unwrap();
        assert_eq!(back, id);
        assert_eq!(id.to_string(), "abc");
    }

    /// The point of the type: the brand is not assignable across resources.
    #[test]
    fn the_brand_survives_a_round_trip_through_the_struct() {
        let note: Id<Note> = Id::new("n1");
        let notebook: Id<Notebook> = note.clone().cast();
        assert_eq!(note.as_str(), notebook.as_str());
        // `note == notebook` does not compile: `PartialEq` is per `T`.
    }

    /// `T` is a resource type and has no reason to be `Clone` or `Send`.
    #[test]
    fn the_marker_does_not_leak_bounds_from_the_resource() {
        fn assert_send<X: Send + Sync + Clone>(_: X) {}
        // `Rc` is neither `Send` nor `Sync`; the identifier branded with it
        // still is, because the marker only names the type.
        assert_send(Id::<std::rc::Rc<()>>::new("x"));
    }

    /// The three descriptions of the wire format have to agree: an identifier
    /// is a string in JSON Schema, in OpenAPI and in TypeScript.
    #[test]
    fn the_openapi_schema_is_a_string_too() {
        use utoipa::{PartialSchema, ToSchema};

        assert_eq!(
            serde_json::to_value(Id::<Note>::schema()).unwrap(),
            serde_json::to_value(String::schema()).unwrap()
        );
        // One name for every `T`, or `Id<Note>` and `Id<Notebook>` would
        // collide in the document.
        assert_eq!(Id::<Note>::name(), "Id");
        assert_eq!(Id::<Notebook>::name(), Id::<Note>::name());
    }

    #[test]
    fn the_schema_is_a_string() {
        let mut generator = schemars::SchemaGenerator::default();
        assert_eq!(
            Id::<Note>::json_schema(&mut generator),
            String::json_schema(&mut generator)
        );
        assert!(Id::<Note>::inline_schema());
    }
}
