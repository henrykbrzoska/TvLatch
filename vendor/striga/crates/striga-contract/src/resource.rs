//! The resource — the unit of the contract everything else is derived from
//! (docs/02-decisions.md D1).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::command::{Action, Command};
use crate::error::{ContractError, Result};
use crate::field::{Dialect, Field, FieldType};
use crate::naming;

/// A contract resource.
///
/// Corresponds to a struct marked `#[striga::resource]`. Derived values (table
/// name, route path, policy names) are **not** stored — they are computed, so
/// that editing one place cannot make them disagree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Resource {
    /// The PascalCase name, e.g. `Device`.
    pub name: String,
    /// An explicit table name; the plural of `name` by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    /// The tenant column enforced in the repository, e.g. `workspace`
    /// (docs/02-decisions.md D3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    pub fields: Vec<Field>,
    /// Whether the resource has `created_at` / `updated_at`.
    #[serde(default = "default_true")]
    pub timestamps: bool,
    /// Whether the resource takes part in the sync log (docs/02-decisions.md
    /// D4).
    #[serde(default = "default_true")]
    pub synced: bool,
    /// The name of the store from `[[data.stores]]` this resource lives in.
    ///
    /// `None` means the project's primary store. It allows keeping documents
    /// in a document database and orders in a relational one — in a single
    /// contract, without two applications.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
}

fn default_true() -> bool {
    true
}

impl Resource {
    /// A resource with no fields — for building in a generator and in tests.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            table: None,
            tenant: None,
            fields: Vec::new(),
            timestamps: true,
            synced: true,
            store: None,
            doc: None,
        }
    }

    /// A resource with an `id` field up front — the shape `striga
    /// make:resource` produces.
    pub fn scaffold(name: impl Into<String>, fields: Vec<Field>) -> Self {
        let name = name.into();
        let mut id = Field::new("id", FieldType::Id(name.clone()));
        id.is_id = true;
        id.doc = Some("The resource identifier.".into());

        let mut all = Vec::with_capacity(fields.len() + 1);
        all.push(id);
        all.extend(fields);

        let mut resource = Self::new(&name);
        resource.fields = all;
        // The doc comment is set here rather than appended by the file
        // generator: the contract file and the model have to be the same
        // thing, otherwise the contract read back from disk hashes differently
        // than the one it came from, and every artifact looks changed at the
        // next `gen`.
        resource.doc = Some(format!("The {} resource.", naming::to_pascal(&name)));
        resource
    }

    pub fn with_table(mut self, table: impl Into<String>) -> Self {
        self.table = Some(table.into());
        self
    }

    pub fn with_tenant(mut self, tenant: impl Into<String>) -> Self {
        self.tenant = Some(tenant.into());
        self
    }

    pub fn with_field(mut self, field: Field) -> Self {
        self.fields.push(field);
        self
    }

    // ── derived names ───────────────────────────────────────────────────────

    /// The table name: explicit, or the plural of the resource name.
    pub fn table_name(&self) -> String {
        self.table
            .clone()
            .unwrap_or_else(|| naming::pluralize(&self.name))
    }

    /// `device` — the name of the module, the file and the i18n key.
    pub fn snake(&self) -> String {
        naming::to_snake(&self.name)
    }

    /// `devices` — the collection in command names and routes.
    pub fn plural_snake(&self) -> String {
        naming::pluralize(&self.name)
    }

    /// `device` / `devices` — Angular component names.
    pub fn kebab(&self) -> String {
        naming::to_kebab(&self.name)
    }

    pub fn plural_kebab(&self) -> String {
        naming::to_kebab(&naming::pluralize(&self.name))
    }

    /// The base HTTP path: `/api/devices`.
    pub fn route_base(&self) -> String {
        format!("/api/{}", self.plural_kebab())
    }

    /// The tenant column in the table: `workspace` → `workspace_id`.
    pub fn tenant_column(&self) -> Option<String> {
        self.tenant
            .as_ref()
            .map(|t| format!("{}_id", naming::to_snake(t)))
    }

    // ── fields ──────────────────────────────────────────────────────────────

    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// The identifier field.
    pub fn id_field(&self) -> Result<&Field> {
        self.fields
            .iter()
            .find(|f| f.is_id)
            .ok_or_else(|| ContractError::MissingId {
                resource: self.name.clone(),
            })
    }

    /// The fields that are columns in the resource table.
    pub fn columns(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|f| f.ty.is_column())
    }

    /// The fields to index — without `id`, which is the primary key.
    pub fn indexes(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|f| f.indexed && !f.is_id)
    }

    /// Sensitive fields — redacted in logs and in the audit trail.
    pub fn sensitive_fields(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|f| f.sensitive)
    }

    /// The fields editable in a form: no `id`, no reverse relations, no
    /// vectors.
    ///
    /// An embedding vector is *computed* from other fields, so in a form it
    /// would be a field nobody fills in, and in the `create` command an
    /// argument that would have to be passed by hand.
    pub fn form_fields(&self) -> impl Iterator<Item = &Field> {
        self.fields
            .iter()
            .filter(|f| !f.is_id && f.ty.is_column() && !f.ty.is_vector())
    }

    /// Vector fields — the input for the vector index generator.
    pub fn vector_fields(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|f| f.ty.is_vector())
    }

    /// Whether the resource has vectors, i.e. whether it needs a vector index.
    pub fn needs_vector_store(&self) -> bool {
        self.vector_fields().next().is_some()
    }

    /// Whether the resource requires a CRDT backend.
    pub fn needs_crdt_backend(&self) -> bool {
        self.fields.iter().any(|f| f.sync.needs_crdt_backend())
    }

    /// The resources this resource refers to.
    pub fn relation_targets(&self) -> Vec<(&Field, &str)> {
        self.fields
            .iter()
            .filter_map(|f| f.ty.relation_target().map(|t| (f, t)))
            .collect()
    }

    // ── derived artifacts ───────────────────────────────────────────────────

    /// The policy name for an action: `device.update`.
    pub fn policy(&self, action: Action) -> String {
        format!("{}.{}", self.snake(), action.as_str())
    }

    /// The commands generated for the resource — CRUD plus list.
    ///
    /// Each one is at the same time an IPC handler, an HTTP route, a CLI
    /// subcommand and an MCP tool (docs/03-architecture.md §4).
    pub fn commands(&self) -> Vec<Command> {
        Action::ALL
            .iter()
            .map(|action| Command::for_resource(self, *action))
            .collect()
    }

    /// Event names: `DeviceCreated` / `DeviceChanged` / `DeviceDeleted`.
    pub fn events(&self) -> Vec<String> {
        let base = naming::to_pascal(&self.name);
        vec![
            format!("{base}Created"),
            format!("{base}Changed"),
            format!("{base}Deleted"),
        ]
    }

    /// The resource's i18n keys — field labels plus view headings.
    pub fn i18n_keys(&self) -> Vec<String> {
        let snake = self.snake();
        let mut keys = vec![
            format!("{snake}.title"),
            format!("{snake}.title.plural"),
            format!("{snake}.action.create"),
            format!("{snake}.action.update"),
            format!("{snake}.action.delete"),
        ];
        for field in self.form_fields() {
            keys.push(field.i18n_key(&self.name));
            if field.is_required() {
                keys.push(format!("{snake}.{}.required", field.name));
            }
            if field.max.is_some() {
                keys.push(format!("{snake}.{}.tooLong", field.name));
            }
        }
        keys
    }

    /// The migration file name without the number: `create_devices`.
    pub fn migration_slug(&self) -> String {
        format!("create_{}", self.table_name())
    }

    /// The `created_at` / `updated_at` columns added by `timestamps`.
    pub fn timestamp_columns(&self, dialect: Dialect) -> Vec<(&'static str, &'static str)> {
        if !self.timestamps {
            return Vec::new();
        }
        let ty = FieldType::DateTime
            .sql_type(dialect)
            .expect("datetime is a column");
        vec![("created_at", ty), ("updated_at", ty)]
    }

    // ── validation ──────────────────────────────────────────────────────────

    /// Checks the resource's consistency in isolation from the rest of the
    /// contract.
    pub fn validate(&self) -> Result<()> {
        if !naming::is_pascal_ident(&self.name) {
            return Err(ContractError::InvalidResourceName {
                name: self.name.clone(),
            });
        }

        let mut seen: Vec<&str> = Vec::with_capacity(self.fields.len());
        let mut id: Option<&str> = None;
        for field in &self.fields {
            if seen.contains(&field.name.as_str()) {
                return Err(ContractError::DuplicateField {
                    resource: self.name.clone(),
                    field: field.name.clone(),
                });
            }
            seen.push(&field.name);

            if field.is_id {
                if let Some(first) = id {
                    return Err(ContractError::DuplicateId {
                        resource: self.name.clone(),
                        first: first.to_string(),
                        second: field.name.clone(),
                    });
                }
                id = Some(&field.name);
            }

            field.validate_sync()?;
        }

        if id.is_none() {
            return Err(ContractError::MissingId {
                resource: self.name.clone(),
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::parse_fields;

    fn device() -> Resource {
        let fields = parse_fields([
            "name:string#",
            "enabled:bool",
            "volume:u8@lww",
            "notes:text@crdt",
            "items:has_many(Item)",
        ])
        .unwrap();
        Resource::scaffold("Device", fields).with_tenant("workspace")
    }

    #[test]
    fn scaffold_puts_the_id_field_first() {
        let r = device();
        assert_eq!(r.fields[0].name, "id");
        assert!(r.fields[0].is_id);
        assert_eq!(r.id_field().unwrap().name, "id");
        r.validate().unwrap();
    }

    #[test]
    fn computes_derived_names() {
        let r = device();
        assert_eq!(r.table_name(), "devices");
        assert_eq!(r.snake(), "device");
        assert_eq!(r.plural_snake(), "devices");
        assert_eq!(r.route_base(), "/api/devices");
        assert_eq!(r.tenant_column().as_deref(), Some("workspace_id"));
        assert_eq!(r.policy(Action::Update), "device.update");
        assert_eq!(r.migration_slug(), "create_devices");
    }

    #[test]
    fn an_explicit_table_name_beats_the_plural() {
        let r = Resource::new("Person").with_table("people");
        assert_eq!(r.table_name(), "people");
    }

    #[test]
    fn has_many_reaches_neither_the_columns_nor_the_form() {
        let r = device();
        assert!(r.columns().all(|f| f.name != "items"));
        assert!(r.form_fields().all(|f| f.name != "items"));
        // `id` is not in the form either — the server assigns it.
        assert!(r.form_fields().all(|f| !f.is_id));
    }

    #[test]
    fn recognises_the_need_for_a_crdt_backend() {
        assert!(device().needs_crdt_backend());
        let plain = Resource::scaffold("Note", parse_fields(["title:string"]).unwrap());
        assert!(!plain.needs_crdt_backend());
    }

    #[test]
    fn generates_events_and_commands() {
        let r = device();
        assert_eq!(
            r.events(),
            vec!["DeviceCreated", "DeviceChanged", "DeviceDeleted"]
        );
        let names: Vec<String> = r.commands().into_iter().map(|c| c.name).collect();
        assert_eq!(
            names,
            vec![
                "create_device",
                "get_device",
                "update_device",
                "delete_device",
                "list_devices",
            ]
        );
    }

    #[test]
    fn rejects_a_resource_without_an_id() {
        let r = Resource::new("Device").with_field(Field::new("name", FieldType::String));
        assert!(matches!(
            r.validate().unwrap_err(),
            ContractError::MissingId { .. }
        ));
    }

    #[test]
    fn rejects_a_duplicate_field() {
        let mut r = device();
        r.fields.push(Field::new("name", FieldType::String));
        assert!(matches!(
            r.validate().unwrap_err(),
            ContractError::DuplicateField { .. }
        ));
    }

    #[test]
    fn rejects_two_id_fields() {
        let mut r = device();
        let mut second = Field::new("uid", FieldType::Uuid);
        second.is_id = true;
        r.fields.push(second);
        assert!(matches!(
            r.validate().unwrap_err(),
            ContractError::DuplicateId { .. }
        ));
    }
}
