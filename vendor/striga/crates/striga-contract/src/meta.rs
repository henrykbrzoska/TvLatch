//! Contract metadata available at runtime.
//!
//! Macros *only collect metadata* and emit calls into this module
//! (docs/02-decisions.md D1, "the boundary of macros"). The same tables are
//! read at runtime by the policy (to know what is allowed), by the MCP server
//! (to expose the tools) and by the audit (to know which arguments to redact).
//!
//! The types are `&'static` and `const`-constructible, because the generator
//! emits them as a static table: the command registry should cost no
//! allocation at startup and should not be changeable afterwards.

use crate::command::{Action, Safety};
use crate::field::{Field, SyncStrategy};
use crate::resource::Resource;
use serde_json::Value;

/// A command argument at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArgMeta {
    pub name: &'static str,
    /// The type in the field mini-language (`string`, `u8`, `belongs_to(Project)`).
    pub ty: &'static str,
    pub optional: bool,
    /// Redacted in logs and in the audit.
    pub sensitive: bool,
    /// The bounds `garde` enforces on this argument, carried so that a tool
    /// schema can state them.
    ///
    /// They were dropped here until Phase 2: the registry is what an MCP tool
    /// schema is built from, and a schema that omits `max = 120` tells an
    /// agent the value is unbounded, which the server then contradicts. A
    /// bound the caller cannot see is a bound the caller walks into.
    pub max: Option<u64>,
    pub min: Option<u64>,
}

/// A resource field at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldMeta {
    pub name: &'static str,
    pub ty: &'static str,
    pub optional: bool,
    pub indexed: bool,
    pub sensitive: bool,
    pub is_id: bool,
    pub sync: SyncStrategy,
    pub max: Option<u64>,
}

/// A resource at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceMeta {
    pub name: &'static str,
    pub table: &'static str,
    pub tenant: Option<&'static str>,
    pub fields: &'static [FieldMeta],
}

impl FieldMeta {
    /// The contract [`Field`] this metadata was emitted from.
    ///
    /// The runtime registry stores the field's type as the mini-language
    /// spelling, so going back is parsing that spelling. It exists because a
    /// runtime backend needs the *mappings* — `sql_column_type`, `ts_type` —
    /// and reimplementing the type table next to the backend would mean two
    /// tables that disagree the first time a type is added
    /// (`striga-data` builds its `create table` through this).
    ///
    /// `Err` means the registry holds a spelling the parser does not accept,
    /// which is a generator bug rather than a user error — hence the round
    /// trip test below.
    pub fn to_field(&self) -> crate::error::Result<Field> {
        let mut flags = String::new();
        if self.optional {
            flags.push('?');
        }
        if self.indexed {
            flags.push('#');
        }
        if self.sensitive {
            flags.push('!');
        }

        let mut field = crate::spec::parse_field(&format!("{}:{}{flags}", self.name, self.ty))?;
        field.is_id = self.is_id;
        field.sync = self.sync;
        field.max = self.max;
        Ok(field)
    }
}

impl ResourceMeta {
    pub fn field(&self, name: &str) -> Option<&FieldMeta> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// The fields redacted in the audit and in `GET /config`.
    pub fn sensitive_fields(&self) -> impl Iterator<Item = &FieldMeta> {
        self.fields.iter().filter(|f| f.sensitive)
    }

    /// The JSON Schema of one record — an MCP tool's `outputSchema`.
    ///
    /// `additionalProperties` is left unset, unlike on a command's *input*.
    /// The input schema is a contract about what the caller may send, where
    /// strictness catches a misspelled argument; the output schema describes
    /// what a backend returned, and a backend that adds a column ahead of the
    /// contract should not make every read look like a protocol violation.
    ///
    /// A `has_many` field is included: it is not a column, but it is part of
    /// the record a reader gets back.
    pub fn json_schema(&self) -> crate::error::Result<serde_json::Value> {
        let mut properties = serde_json::Map::new();
        let mut required: Vec<serde_json::Value> = Vec::new();

        for field in self.fields {
            let parsed = field.to_field()?;
            properties.insert(field.name.to_string(), parsed.json_schema());
            if !field.optional {
                required.push(field.name.into());
            }
        }

        Ok(serde_json::json!({
            "type": "object",
            "properties": serde_json::Value::Object(properties),
            "required": serde_json::Value::Array(required),
        }))
    }
}

/// A command at runtime — the unit of permissions, audit, the event, the MCP
/// tool and undo (docs/03-architecture.md §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandMeta {
    pub name: &'static str,
    pub policy: &'static str,
    pub resource: Option<&'static str>,
    pub action: Option<Action>,
    pub safety: Safety,
    pub audit: bool,
    pub events: &'static [&'static str],
    pub args: &'static [ArgMeta],
    /// The return type as a human reads it and as the MCP schema needs it.
    pub returns: &'static str,
    pub doc: Option<&'static str>,
}

impl CommandMeta {
    /// Whether the command is visible in `ai:serve --read-only` mode.
    pub fn available_read_only(&self) -> bool {
        self.safety.available_read_only()
    }

    /// The arguments whose values must not be written to the audit.
    pub fn sensitive_args(&self) -> impl Iterator<Item = &ArgMeta> {
        self.args.iter().filter(|a| a.sensitive)
    }

    /// The one-line description an agent reads — the MCP tool's
    /// `description` and the `striga ai:tools` line.
    ///
    /// A doc comment on the command wins. Without one the sentence is derived
    /// from the action and the resource, because a tool with no description is
    /// a tool a model guesses at: "create_note" and "create_notebook" are one
    /// character apart and an agent picking between them from the name alone
    /// is the cheapest avoidable error in the whole surface.
    pub fn describe(&self) -> String {
        if let Some(doc) = self.doc {
            return doc.to_string();
        }
        let Some((action, resource)) = self.action.zip(self.resource) else {
            return format!("Run the `{}` command.", self.name);
        };
        match action {
            Action::Create => format!("Create a `{resource}`."),
            Action::Read => format!("Read one `{resource}` by its identifier."),
            Action::Update => format!("Update the named fields of one `{resource}`."),
            Action::Delete => format!("Delete one `{resource}` by its identifier."),
            Action::List => format!("List every `{resource}` visible in this tenant."),
        }
    }

    /// The JSON Schema of this command's arguments — the MCP tool's
    /// `inputSchema`.
    ///
    /// It lives here, beside the registry, rather than in `striga-mcp`,
    /// because the tool list has to stay *a function of the registry* and not
    /// a second model of it (docs/18-phase2-kickoff.md §1.1). `striga-mcp`
    /// adds the envelope; the shape is decided once, here, where it can be
    /// tested without an MCP client.
    ///
    /// `additionalProperties` is `false`: an argument the command does not
    /// declare has no effect, and a schema that accepts it would let an agent
    /// believe a misspelled argument was applied.
    pub fn input_schema(&self) -> crate::error::Result<serde_json::Value> {
        use serde_json::{Map, Value};

        let mut properties = Map::new();
        let mut required: Vec<Value> = Vec::new();

        for arg in self.args {
            let field = arg.to_field()?;
            let mut schema = field.json_schema();

            // The only prose the registry can offer about an identifier is
            // what it points at, and an agent needs it: `id` as a bare string
            // says nothing about which `list_*` call produces a usable value.
            //
            // Not `relation_target()`: that answers "which resource does this
            // *relation* constrain", and the primary key is not a relation.
            // Here both are the same question — which resource's identifiers
            // belong in this argument.
            let identifies = match &field.ty {
                crate::field::FieldType::Id(target)
                | crate::field::FieldType::BelongsTo(target)
                | crate::field::FieldType::HasMany(target) => Some(target.clone()),
                _ => None,
            };
            if let Some(target) = identifies
                && let Some(object) = schema.as_object_mut()
                && !object.contains_key("description")
            {
                object.insert(
                    "description".into(),
                    format!("the identifier of a `{target}`").into(),
                );
            }

            properties.insert(arg.name.to_string(), schema);
            if !arg.optional {
                required.push(arg.name.into());
            }
        }

        Ok(serde_json::json!({
            "type": "object",
            "properties": Value::Object(properties),
            "required": Value::Array(required),
            "additionalProperties": false,
        }))
    }
}

impl ArgMeta {
    /// The contract [`Field`] this argument was emitted from.
    ///
    /// The counterpart of [`FieldMeta::to_field`], and it exists for the same
    /// reason: the registry stores a type as its mini-language spelling, so
    /// anything that needs the *mappings* has to parse the spelling back
    /// rather than keep a second type table beside this one.
    pub fn to_field(&self) -> crate::error::Result<Field> {
        let mut flags = String::new();
        if self.optional {
            flags.push('?');
        }
        if self.sensitive {
            flags.push('!');
        }

        let mut field = crate::spec::parse_field(&format!("{}:{}{flags}", self.name, self.ty))?;
        field.max = self.max;
        field.min = self.min;
        Ok(field)
    }
}

/// An event at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventMeta {
    pub name: &'static str,
    /// The type in the stream envelope: `note.changed`.
    pub wire_type: &'static str,
    pub resource: Option<&'static str>,
}

/// The application metadata registry — what the generator emits as one constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Registry {
    pub app: &'static str,
    /// The hash of the contract the registry was built from. The server reports
    /// it at startup, so it is visible at once whether the client and the
    /// server are talking about the same contract.
    pub contract_hash: &'static str,
    pub resources: &'static [ResourceMeta],
    pub commands: &'static [CommandMeta],
    pub events: &'static [EventMeta],
}

impl Registry {
    pub fn resource(&self, name: &str) -> Option<&ResourceMeta> {
        self.resources.iter().find(|r| r.name == name)
    }

    pub fn command(&self, name: &str) -> Option<&CommandMeta> {
        self.commands.iter().find(|c| c.name == name)
    }

    pub fn event(&self, name: &str) -> Option<&EventMeta> {
        self.events.iter().find(|e| e.name == name)
    }

    /// The commands visible to an agent in a given mode.
    pub fn tools(&self, read_only: bool) -> impl Iterator<Item = &CommandMeta> {
        self.commands
            .iter()
            .filter(move |c| !read_only || c.available_read_only())
    }

    /// The JSON Schema of what a command returns, or `None` when it returns
    /// nothing.
    ///
    /// It needs the registry rather than the command alone, because a command
    /// names its resource and the fields live on the resource. The shape
    /// follows the *action*, not the `returns` string: `returns` is prose for
    /// a human (`"Note[]"`), and re-parsing prose to recover a shape the
    /// action already states would be a second answer to one question.
    pub fn output_schema(&self, command: &CommandMeta) -> crate::error::Result<Option<Value>> {
        let Some((action, name)) = command.action.zip(command.resource) else {
            return Ok(None);
        };
        let Some(resource) = self.resource(name) else {
            return Ok(None);
        };

        Ok(match action {
            Action::Delete => None,
            Action::List => Some(serde_json::json!({
                "type": "array",
                "items": resource.json_schema()?,
            })),
            Action::Create | Action::Read | Action::Update => Some(resource.json_schema()?),
        })
    }

    /// Policy names without duplicates, in declaration order.
    pub fn policies(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        for command in self.commands {
            if !out.contains(&command.policy) {
                out.push(command.policy);
            }
        }
        out
    }
}

/// The field type in the mini-language — the bridge between the model and the metadata.
///
/// The generator emits this text into the static table, and `striga ai:tools`
/// and the MCP schemas show it to a human and to an agent. One place therefore
/// decides what a type is called, whoever the consumer is.
pub fn type_spec(field: &Field) -> String {
    use crate::field::FieldType;
    fn render(ty: &FieldType) -> String {
        match ty {
            FieldType::String => "string".into(),
            FieldType::Text => "text".into(),
            FieldType::Bool => "bool".into(),
            FieldType::U8 => "u8".into(),
            FieldType::U16 => "u16".into(),
            FieldType::U32 => "u32".into(),
            FieldType::U64 => "u64".into(),
            FieldType::I8 => "i8".into(),
            FieldType::I16 => "i16".into(),
            FieldType::I32 => "i32".into(),
            FieldType::I64 => "i64".into(),
            FieldType::F32 => "f32".into(),
            FieldType::F64 => "f64".into(),
            FieldType::DateTime => "datetime".into(),
            FieldType::Date => "date".into(),
            FieldType::Uuid => "uuid".into(),
            FieldType::Json => "json".into(),
            FieldType::Vector { dims } => format!("vector({dims})"),
            FieldType::List(inner) => format!("{}[]", render(inner)),
            FieldType::Enum { variants } => format!("enum({})", variants.join(",")),
            FieldType::BelongsTo(target) => format!("belongs_to({target})"),
            FieldType::HasMany(target) => format!("has_many({target})"),
            FieldType::Id(target) => format!("id({target})"),
        }
    }
    render(&field.ty)
}

/// A resource described for a human and for an agent: `Note (notes, tenant=workspace)`.
pub fn resource_summary(resource: &Resource) -> String {
    match &resource.tenant {
        Some(tenant) => format!(
            "{} ({}, tenant={tenant})",
            resource.name,
            resource.table_name()
        ),
        None => format!("{} ({})", resource.name, resource.table_name()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::parse_field;

    #[test]
    fn the_type_spelling_round_trips_to_the_mini_language() {
        for spec in [
            "name:string",
            "body:text",
            "done:bool",
            "volume:u8",
            "tags:string[]",
            "kind:enum(a,b,c)",
            "project:belongs_to(Project)",
            "items:has_many(Item)",
        ] {
            let field = parse_field(spec).unwrap();
            let (_, ty) = spec.split_once(':').unwrap();
            let ty = ty.trim_end_matches(['?', '#', '!']);
            assert_eq!(
                type_spec(&field),
                ty,
                "the type spelling has to be pasteable back into `make:resource`"
            );
        }
    }

    static NOTES: Registry = Registry {
        app: "demo-notes",
        contract_hash: "deadbeef",
        resources: &[ResourceMeta {
            name: "Note",
            table: "notes",
            tenant: Some("workspace"),
            fields: &[FieldMeta {
                name: "secret",
                ty: "string",
                optional: true,
                indexed: false,
                sensitive: true,
                is_id: false,
                sync: SyncStrategy::Lww,
                max: None,
            }],
        }],
        commands: &[
            CommandMeta {
                name: "list_notes",
                policy: "note.list",
                resource: Some("Note"),
                action: Some(Action::List),
                safety: Safety::ReadOnly,
                audit: false,
                events: &[],
                args: &[],
                returns: "Note[]",
                doc: None,
            },
            CommandMeta {
                name: "delete_note",
                policy: "note.delete",
                resource: Some("Note"),
                action: Some(Action::Delete),
                safety: Safety::Destructive,
                audit: true,
                events: &["NoteDeleted"],
                args: &[ArgMeta {
                    name: "id",
                    ty: "id(Note)",
                    optional: false,
                    sensitive: false,
                    max: None,
                    min: None,
                }],
                returns: "()",
                doc: None,
            },
        ],
        events: &[EventMeta {
            name: "NoteDeleted",
            wire_type: "note.deleted",
            resource: Some("Note"),
        }],
    };

    /// The loop the test above opens, closed from the other side: a runtime
    /// `FieldMeta` must map back onto the model the generator emitted it from,
    /// or `striga-data` builds its schema from a different contract than the
    /// migration did.
    #[test]
    fn runtime_metadata_maps_back_onto_the_contract_field() {
        for spec in [
            "name:string#",
            "body:text",
            "done:bool",
            "volume:u8",
            "ratio:f32?",
            "at:datetime",
            "on:date",
            "uid:uuid",
            "payload:json",
            "tags:string[]",
            "kind:enum(a,b,c)",
            "project:belongs_to(Project)",
            "items:has_many(Item)",
            "id:id(Note)",
            "embedding:vector(1536)",
            "secret:string!",
        ] {
            let field = parse_field(spec).unwrap();
            let meta = FieldMeta {
                name: Box::leak(field.name.clone().into_boxed_str()),
                ty: Box::leak(type_spec(&field).into_boxed_str()),
                optional: field.optional,
                indexed: field.indexed,
                sensitive: field.sensitive,
                is_id: field.is_id,
                sync: field.sync,
                max: field.max,
            };

            let back = meta.to_field().unwrap_or_else(|err| {
                panic!("`{spec}` did not survive the registry round trip: {err}")
            });
            assert_eq!(back, field, "`{spec}`");
        }
    }

    #[test]
    fn the_registry_is_static_and_searchable() {
        assert_eq!(NOTES.command("delete_note").unwrap().policy, "note.delete");
        assert_eq!(NOTES.resource("Note").unwrap().table, "notes");
        assert_eq!(
            NOTES.event("NoteDeleted").unwrap().wire_type,
            "note.deleted"
        );
        assert_eq!(NOTES.policies(), vec!["note.list", "note.delete"]);
    }

    #[test]
    fn read_only_mode_hides_mutations() {
        let tools: Vec<&str> = NOTES.tools(true).map(|c| c.name).collect();
        assert_eq!(tools, vec!["list_notes"]);
        assert_eq!(NOTES.tools(false).count(), 2);
    }

    #[test]
    fn points_at_what_to_redact_in_the_audit() {
        let resource = NOTES.resource("Note").unwrap();
        let names: Vec<&str> = resource.sensitive_fields().map(|f| f.name).collect();
        assert_eq!(names, vec!["secret"]);
    }

    /// Optional is absent from `required`, never `"null"` in the type: on an
    /// update, a sent null means "set this column to null", which is the
    /// opposite of "leave it alone".
    #[test]
    fn an_optional_argument_is_omitted_from_required_not_made_nullable() {
        let command = CommandMeta {
            name: "update_note",
            policy: "note.update",
            resource: Some("Note"),
            action: Some(Action::Update),
            safety: Safety::Mutating,
            audit: true,
            events: &[],
            args: &[
                ArgMeta {
                    name: "id",
                    ty: "id(Note)",
                    optional: false,
                    sensitive: false,
                    max: None,
                    min: None,
                },
                ArgMeta {
                    name: "title",
                    ty: "string",
                    optional: true,
                    sensitive: false,
                    max: None,
                    min: None,
                },
            ],
            returns: "Note",
            doc: None,
        };

        let schema = command.input_schema().unwrap();
        assert_eq!(schema["required"], serde_json::json!(["id"]));
        assert_eq!(schema["properties"]["title"]["type"], "string");
        assert_eq!(schema["additionalProperties"], false);
    }

    /// The bound `garde` enforces has to reach the schema, or an agent is told
    /// the value is unbounded and the server then contradicts it. The kind of
    /// bound follows the type, the way `garde` splits it.
    #[test]
    fn a_declared_bound_reaches_the_argument_schema() {
        let command = CommandMeta {
            name: "create_note",
            policy: "note.create",
            resource: Some("Note"),
            action: Some(Action::Create),
            safety: Safety::Mutating,
            audit: true,
            events: &[],
            args: &[
                ArgMeta {
                    name: "title",
                    ty: "string",
                    optional: false,
                    sensitive: false,
                    max: Some(120),
                    min: Some(1),
                },
                ArgMeta {
                    name: "priority",
                    ty: "u8",
                    optional: false,
                    sensitive: false,
                    max: Some(10),
                    min: None,
                },
            ],
            returns: "Note",
            doc: None,
        };

        let schema = command.input_schema().unwrap();
        assert_eq!(schema["properties"]["title"]["maxLength"], 120);
        assert_eq!(schema["properties"]["title"]["minLength"], 1);
        assert_eq!(
            schema["properties"]["priority"]["maximum"], 10,
            "a number's bound is its value, not its length"
        );
        assert_eq!(
            schema["properties"]["priority"]["minimum"], 0,
            "and the type's own floor survives when nothing overrides it"
        );
    }

    /// A 64-bit bound is deliberately absent: it does not round-trip through
    /// IEEE-754, which is how most JSON Schema validators compare numbers.
    #[test]
    fn integer_bounds_are_emitted_only_where_they_are_exact() {
        use crate::field::FieldType;
        assert_eq!(FieldType::U8.json_schema()["maximum"], 255);
        assert_eq!(FieldType::I32.json_schema()["minimum"], i32::MIN);
        assert_eq!(FieldType::U64.json_schema()["minimum"], 0);
        assert!(FieldType::U64.json_schema().get("maximum").is_none());
        assert!(FieldType::I64.json_schema().get("minimum").is_none());
    }

    #[test]
    fn the_output_schema_follows_the_action_and_a_delete_has_none() {
        let list = NOTES
            .output_schema(NOTES.command("list_notes").unwrap())
            .unwrap()
            .expect("a list returns records");
        assert_eq!(list["type"], "array");
        assert_eq!(list["items"]["properties"]["secret"]["type"], "string");
        assert_eq!(
            list["items"]["required"],
            serde_json::json!([]),
            "`secret` is optional, so no field is required"
        );

        assert!(
            NOTES
                .output_schema(NOTES.command("delete_note").unwrap())
                .unwrap()
                .is_none(),
            "a delete returns nothing, so it declares no output schema"
        );
    }

    #[test]
    fn a_command_without_a_doc_comment_still_describes_itself() {
        assert_eq!(
            NOTES.command("list_notes").unwrap().describe(),
            "List every `Note` visible in this tenant."
        );
        assert_eq!(
            NOTES.command("delete_note").unwrap().describe(),
            "Delete one `Note` by its identifier."
        );
    }
}
