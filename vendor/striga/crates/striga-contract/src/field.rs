//! Resource fields: type, flags, sync strategy and the mappings onto Rust,
//! SQL and TypeScript.
//!
//! The mappings are methods on the type rather than tables in the generator,
//! because the generator is only one of the consumers — the same `ts_type()`
//! is needed in `gen:ts`, in the form schema and in an MCP tool description.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{ContractError, Result};
use crate::naming;

/// The SQL dialect a column type is computed for.
///
/// SQLite locally, Postgres in hub mode — the same migration generated twice,
/// never written by hand (docs/02-decisions.md D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Dialect {
    Sqlite,
    Postgres,
}

/// A field type in the contract.
///
/// The variants map 1:1 onto the field mini-language from docs/06-cli.md §2;
/// every new variant has to get a mapping in all the methods below, otherwise
/// compilation fails — and that is deliberate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "kind", content = "arg")]
pub enum FieldType {
    /// Short text — a `text` column, an `input` in the form.
    String,
    /// Long text — the same column, a `textarea` in the form.
    Text,
    Bool,
    U8,
    U16,
    U32,
    U64,
    I8,
    I16,
    I32,
    I64,
    F32,
    F64,
    DateTime,
    Date,
    Uuid,
    /// Arbitrary JSON — an escape hatch, not a default choice.
    Json,
    /// An embedding vector of fixed width: `embedding:vector(1536)`.
    ///
    /// The width is part of the type because it is part of the contract with
    /// the model that produces it — switching to a model with a different
    /// width is a schema change, not a configuration detail. A vector field
    /// reaches neither the form nor the table in the UI: it is computed, not
    /// typed in.
    Vector {
        dims: u32,
    },
    /// A list of scalar values.
    List(Box<FieldType>),
    /// An enum: a Rust type + a TypeScript union + a `select` in the form.
    Enum {
        variants: Vec<String>,
    },
    /// A foreign key to another resource + an index.
    BelongsTo(String),
    /// The reverse relation — not a column.
    HasMany(String),
    /// A resource identifier (`Id<Device>`).
    Id(String),
}

impl FieldType {
    /// Whether the type is a number — the gate for the `@max` / `@min` /
    /// `@sum` strategies.
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
                | Self::F32
                | Self::F64
        )
    }

    /// Whether the type is text — the gate for `@crdt`.
    pub fn is_textual(&self) -> bool {
        matches!(self, Self::String | Self::Text)
    }

    pub fn is_list(&self) -> bool {
        matches!(self, Self::List(_))
    }

    /// Whether the field has a column of its own in the resource table.
    ///
    /// `has_many` is the reverse relation: the column sits on the other side.
    pub fn is_column(&self) -> bool {
        !matches!(self, Self::HasMany(_))
    }

    /// The resource a relation points at — for contract consistency checks.
    pub fn relation_target(&self) -> Option<&str> {
        match self {
            Self::BelongsTo(t) | Self::HasMany(t) => Some(t),
            _ => None,
        }
    }

    /// The Rust type inside the resource struct (without `Option<…>`, which
    /// `Field` adds).
    ///
    /// `owner` is the field name — an enum has no name of its own in the
    /// mini-language, so its type is named after the field that declares it.
    pub fn rust_type(&self, owner: &str) -> String {
        match self {
            Self::String | Self::Text => "String".into(),
            Self::Bool => "bool".into(),
            Self::U8 => "u8".into(),
            Self::U16 => "u16".into(),
            Self::U32 => "u32".into(),
            Self::U64 => "u64".into(),
            Self::I8 => "i8".into(),
            Self::I16 => "i16".into(),
            Self::I32 => "i32".into(),
            Self::I64 => "i64".into(),
            Self::F32 => "f32".into(),
            Self::F64 => "f64".into(),
            Self::DateTime => "DateTime<Utc>".into(),
            Self::Date => "NaiveDate".into(),
            Self::Uuid => "Uuid".into(),
            Self::Json => "serde_json::Value".into(),
            Self::Vector { .. } => "Vec<f32>".into(),
            Self::List(inner) => format!("Vec<{}>", inner.rust_type(owner)),
            Self::Enum { .. } => naming::to_pascal(owner),
            Self::BelongsTo(target) => format!("Id<{}>", naming::to_pascal(target)),
            Self::HasMany(target) => format!("Vec<Id<{}>>", naming::to_pascal(target)),
            Self::Id(target) => format!("Id<{}>", naming::to_pascal(target)),
        }
    }

    /// The column type in a given dialect; `None` for fields that are not
    /// columns.
    pub fn sql_type(&self, dialect: Dialect) -> Option<&'static str> {
        use Dialect::{Postgres, Sqlite};
        let ty = match (self, dialect) {
            (Self::HasMany(_), _) => return None,

            (Self::String | Self::Text, _) => "text",
            (Self::Bool, Sqlite) => "integer",
            (Self::Bool, Postgres) => "boolean",

            (Self::U8 | Self::U16 | Self::U32 | Self::I8 | Self::I16 | Self::I32, Sqlite) => {
                "integer"
            }
            (Self::U8 | Self::U16 | Self::I8 | Self::I16, Postgres) => "smallint",
            (Self::U32 | Self::I32, Postgres) => "integer",
            (Self::U64 | Self::I64, Sqlite) => "integer",
            (Self::U64 | Self::I64, Postgres) => "bigint",
            (Self::F32 | Self::F64, Sqlite) => "real",
            (Self::F32, Postgres) => "real",
            (Self::F64, Postgres) => "double precision",

            (Self::DateTime, Sqlite) => "text",
            (Self::DateTime, Postgres) => "timestamptz",
            (Self::Date, Sqlite) => "text",
            (Self::Date, Postgres) => "date",
            (Self::Uuid, Sqlite) => "text",
            (Self::Uuid, Postgres) => "uuid",

            // Lists and JSON are stored as JSON — as text in SQLite, as jsonb
            // in Postgres so they can be indexed.
            (Self::Json | Self::List(_), Sqlite) => "text",
            (Self::Json | Self::List(_), Postgres) => "jsonb",

            // Vector: raw bytes in SQLite (`sqlite-vec` reads a blob), the
            // pgvector type in Postgres — the width is added by
            // `sql_column_type`, because a `&'static str` cannot hold it.
            (Self::Vector { .. }, Sqlite) => "blob",
            (Self::Vector { .. }, Postgres) => "vector",

            (Self::Enum { .. }, _) => "text",
            (Self::BelongsTo(_) | Self::Id(_), Sqlite) => "text",
            (Self::BelongsTo(_) | Self::Id(_), Postgres) => "uuid",
        };
        Some(ty)
    }

    /// The column type together with the parameter a `&'static str` cannot
    /// hold.
    ///
    /// `vector(1536)` in pgvector has to carry the width, because the database
    /// checks it on insert — and that is exactly the check we want: an
    /// embedding from another model will not slip in quietly.
    pub fn sql_column_type(&self, dialect: Dialect) -> Option<String> {
        let base = self.sql_type(dialect)?;
        Some(match (self, dialect) {
            (Self::Vector { dims }, Dialect::Postgres) => format!("{base}({dims})"),
            _ => base.to_string(),
        })
    }

    /// Whether the field is an embedding vector.
    pub fn is_vector(&self) -> bool {
        matches!(self, Self::Vector { .. })
    }

    /// The TypeScript type for the DTO and the client.
    pub fn ts_type(&self) -> String {
        match self {
            Self::String | Self::Text => "string".into(),
            Self::Bool => "boolean".into(),
            Self::U8
            | Self::U16
            | Self::U32
            | Self::U64
            | Self::I8
            | Self::I16
            | Self::I32
            | Self::I64
            | Self::F32
            | Self::F64 => "number".into(),
            // Time on the wire is an ISO-8601 string — a `Date` in the DTO
            // forces every consumer to revive the value after `JSON.parse`.
            Self::DateTime | Self::Date | Self::Uuid => "string".into(),
            Self::Json => "unknown".into(),
            Self::Vector { .. } => "number[]".into(),
            Self::List(inner) => format!("{}[]", inner.ts_type()),
            Self::Enum { variants } => variants
                .iter()
                .map(|v| format!("\u{27}{v}\u{27}"))
                .collect::<Vec<_>>()
                .join(" | "),
            Self::BelongsTo(target) | Self::Id(target) => {
                format!("Id<\u{27}{target}\u{27}>")
            }
            Self::HasMany(target) => format!("Id<\u{27}{target}\u{27}>[]"),
        }
    }

    /// The control in `form-from-schema`.
    pub fn form_control(&self) -> &'static str {
        match self {
            Self::Text => "textarea",
            Self::Bool => "checkbox",
            Self::Enum { .. } => "select",
            Self::DateTime => "datetime",
            Self::Date => "date",
            Self::List(_) => "chips",
            Self::Json => "json",
            // A vector is not a control: a model computes it, not the user.
            Self::Vector { .. } => "hidden",
            Self::BelongsTo(_) => "reference",
            Self::HasMany(_) => "reference-list",
            t if t.is_numeric() => "number",
            _ => "input",
        }
    }

    /// The JSON Schema of one value of this type.
    ///
    /// The fifth mapping beside `rust_type` / `sql_type` / `ts_type` /
    /// `form_control`, and it exists for the same reason they do: an MCP tool
    /// schema and a form schema are two consumers of one answer to "what shape
    /// is this value", and a second table beside this one would disagree the
    /// first time a type is added (docs/11-automation.md §2).
    ///
    /// Two choices worth stating:
    ///
    /// 1. **the integer bounds are emitted, but only where they are exact in a
    ///    double.** `u8` is `0..=255` in the contract, so a schema that omits
    ///    it invites an agent to send `300` and learn about the bound from a
    ///    deserialiser error. `u64::MAX` is a different matter: most JSON
    ///    Schema validators compare in IEEE-754, where it does not round-trip,
    ///    so a bound there would be a number that is wrong rather than
    ///    helpful. A 64-bit type therefore gets only its sign bound, which is
    ///    exact and is the half an agent can actually violate;
    /// 2. **an identifier is a bare `{"type": "string"}`**, which is what
    ///    `Id<T>`'s own `JsonSchema` impl produces ([`crate::id`]). The
    ///    resource it points at goes in the *description*, not into a custom
    ///    keyword — a non-standard key is a key a client may drop.
    pub fn json_schema(&self) -> serde_json::Value {
        use serde_json::json;

        fn int(min: i64, max: i64) -> serde_json::Value {
            json!({ "type": "integer", "minimum": min, "maximum": max })
        }

        match self {
            Self::String | Self::Text => json!({ "type": "string" }),
            Self::Bool => json!({ "type": "boolean" }),
            Self::U8 => int(0, u8::MAX.into()),
            Self::U16 => int(0, u16::MAX.into()),
            Self::U32 => int(0, u32::MAX.into()),
            Self::I8 => int(i8::MIN.into(), i8::MAX.into()),
            Self::I16 => int(i16::MIN.into(), i16::MAX.into()),
            Self::I32 => int(i32::MIN.into(), i32::MAX.into()),
            Self::U64 => json!({ "type": "integer", "minimum": 0 }),
            Self::I64 => json!({ "type": "integer" }),
            Self::F32 | Self::F64 => json!({ "type": "number" }),
            // The same reasoning as `ts_type`: time on the wire is an
            // ISO-8601 string, so the schema names the format rather than
            // inventing a type.
            Self::DateTime => json!({ "type": "string", "format": "date-time" }),
            Self::Date => json!({ "type": "string", "format": "date" }),
            Self::Uuid => json!({ "type": "string", "format": "uuid" }),
            // An empty schema is JSON Schema's "anything", which is exactly
            // what the escape hatch promises.
            Self::Json => json!({}),
            Self::Vector { dims } => json!({
                "type": "array",
                "items": { "type": "number" },
                "minItems": dims,
                "maxItems": dims,
            }),
            Self::List(inner) => json!({ "type": "array", "items": inner.json_schema() }),
            Self::Enum { variants } => json!({ "type": "string", "enum": variants }),
            Self::BelongsTo(_) | Self::Id(_) => json!({ "type": "string" }),
            Self::HasMany(_) => json!({ "type": "array", "items": { "type": "string" } }),
        }
    }
}

/// The conflict resolution strategy — declared per field
/// (docs/02-decisions.md D4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SyncStrategy {
    /// Last-write-wins — the default for scalar fields.
    #[default]
    Lww,
    Max,
    Min,
    Sum,
    SetUnion,
    /// A field that is genuinely edited concurrently; requires a CRDT backend
    /// (Phase 4).
    CrdtText,
}

impl SyncStrategy {
    /// The spelling in the field mini-language (`volume:u8@lww`).
    pub fn as_spec(&self) -> &'static str {
        match self {
            Self::Lww => "lww",
            Self::Max => "max",
            Self::Min => "min",
            Self::Sum => "sum",
            Self::SetUnion => "union",
            Self::CrdtText => "crdt",
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        Some(match token {
            "lww" => Self::Lww,
            "max" => Self::Max,
            "min" => Self::Min,
            "sum" => Self::Sum,
            "union" | "set_union" => Self::SetUnion,
            "crdt" | "crdt_text" => Self::CrdtText,
            _ => return None,
        })
    }

    /// Whether the strategy needs a CRDT backend.
    ///
    /// A `true` for a single field settles the dependency of the whole
    /// application, so `striga doctor` asks about it, not the generator.
    pub fn needs_crdt_backend(&self) -> bool {
        matches!(self, Self::CrdtText)
    }
}

/// A resource field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Field {
    /// The snake_case name — also the column name.
    pub name: String,
    pub ty: FieldType,
    /// `name:string?` — `Option<T>` in Rust, a column without `not null`.
    #[serde(default)]
    pub optional: bool,
    /// `name:string#` — an index in the migration.
    #[serde(default)]
    pub indexed: bool,
    /// `secret:string!` — redacted in logs, in the audit trail and in
    /// `GET /config`.
    #[serde(default)]
    pub sensitive: bool,
    /// The resource identifier field.
    #[serde(default)]
    pub is_id: bool,
    #[serde(default)]
    pub sync: SyncStrategy,
    /// The upper bound on length/value — for `garde` and for Signal Forms
    /// validators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
}

impl Field {
    pub fn new(name: impl Into<String>, ty: FieldType) -> Self {
        Self {
            name: name.into(),
            ty,
            optional: false,
            indexed: false,
            sensitive: false,
            is_id: false,
            sync: SyncStrategy::default(),
            max: None,
            min: None,
            doc: None,
        }
    }

    /// The Rust type of the field together with `Option<…>`.
    pub fn rust_type(&self) -> String {
        let inner = self.ty.rust_type(&self.name);
        if self.optional {
            format!("Option<{inner}>")
        } else {
            inner
        }
    }

    /// The TypeScript type together with `| null`.
    pub fn ts_type(&self) -> String {
        let inner = self.ty.ts_type();
        if self.optional {
            format!("{inner} | null")
        } else {
            inner
        }
    }

    /// The JSON Schema of this field, with its declared bounds and doc line.
    ///
    /// `optional` is **not** expressed here. In JSON Schema a value that may
    /// be left out is one the enclosing object does not list in `required`,
    /// and that is how the MCP tool schema spells it
    /// ([`FieldType::json_schema`] is the per-value half). Adding `"null"` to
    /// the type instead would invite an agent to *send* null on an update,
    /// which means "set this column to null", not "leave it alone" — the
    /// opposite of what optional means at the call site.
    ///
    /// The bounds follow `garde`'s split, and only it: a bound on text is a
    /// length, a bound on a number is a value, and a bound on anything else is
    /// not enforced server-side, so stating it in the schema would promise
    /// something nothing checks.
    pub fn json_schema(&self) -> serde_json::Value {
        let mut schema = self.ty.json_schema();
        let Some(object) = schema.as_object_mut() else {
            return schema;
        };

        let (min_key, max_key) = if self.ty.is_textual() {
            ("minLength", "maxLength")
        } else if self.ty.is_numeric() {
            ("minimum", "maximum")
        } else {
            ("", "")
        };
        if !min_key.is_empty() {
            if let Some(min) = self.min {
                object.insert(min_key.into(), min.into());
            }
            if let Some(max) = self.max {
                object.insert(max_key.into(), max.into());
            }
        }

        if let Some(doc) = &self.doc {
            object.insert("description".into(), doc.clone().into());
        }
        schema
    }

    /// The i18n key of the field label.
    pub fn i18n_key(&self, resource: &str) -> String {
        format!("{}.{}.label", naming::to_snake(resource), self.name)
    }

    /// Whether the field is required in the form.
    pub fn is_required(&self) -> bool {
        !self.optional && !self.is_id
    }

    /// Checks that the declared strategy makes sense for the type.
    ///
    /// `@sum` on a string is a typo, not a design decision — better to fail at
    /// `make:resource` than at the first sync conflict on a client.
    pub fn validate_sync(&self) -> Result<()> {
        let mismatch = |reason: &'static str| {
            Err(ContractError::SyncStrategyMismatch {
                field: self.name.clone(),
                ty: format!("{:?}", self.ty),
                strategy: self.sync.as_spec().to_string(),
                reason,
            })
        };
        match self.sync {
            SyncStrategy::Lww => Ok(()),
            SyncStrategy::Max | SyncStrategy::Min | SyncStrategy::Sum if self.ty.is_numeric() => {
                Ok(())
            }
            SyncStrategy::Max | SyncStrategy::Min | SyncStrategy::Sum => {
                mismatch("arithmetic strategies require a numeric field")
            }
            SyncStrategy::SetUnion if self.ty.is_list() => Ok(()),
            SyncStrategy::SetUnion => mismatch("`@union` requires a list"),
            SyncStrategy::CrdtText if self.ty.is_textual() => Ok(()),
            SyncStrategy::CrdtText => mismatch("`@crdt` requires a textual field"),
        }
    }
}
