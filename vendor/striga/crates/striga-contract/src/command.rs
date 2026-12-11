//! Commands and events.
//!
//! A command is the unit of permissions, audit, sync, MCP tooling, undo and
//! testing (docs/03-architecture.md §4). That is why the policy name, the
//! safety classification and the event list are not optional annotations —
//! they live in the type.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{ContractError, Result};
use crate::field::{Field, FieldType};
use crate::naming;
use crate::resource::Resource;

/// The CRUD action a command and a policy entry are generated for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Create,
    Read,
    Update,
    Delete,
    List,
}

impl Action {
    /// The order here is the generation order — stable, because it ends up in
    /// generator snapshots.
    pub const ALL: [Action; 5] = [
        Action::Create,
        Action::Read,
        Action::Update,
        Action::Delete,
        Action::List,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Read => "read",
            Self::Update => "update",
            Self::Delete => "delete",
            Self::List => "list",
        }
    }

    /// The verb in the command name. `read` → `get_`, because `read_device`
    /// reads like a stream rather than fetching a single record.
    pub fn verb(&self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Read => "get",
            Self::Update => "update",
            Self::Delete => "delete",
            Self::List => "list",
        }
    }

    pub fn safety(&self) -> Safety {
        match self {
            Self::Read | Self::List => Safety::ReadOnly,
            Self::Create | Self::Update => Safety::Mutating,
            Self::Delete => Safety::Destructive,
        }
    }

    /// The HTTP method of the generated route.
    pub fn http_method(&self) -> &'static str {
        match self {
            Self::Create => "POST",
            Self::Read | Self::List => "GET",
            Self::Update => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

/// The safety classification of a command.
///
/// Decides what an agent sees under `ai:serve --read-only` and how a policy
/// resolves it by default (docs/06-cli.md §4).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Safety {
    /// Does not change state — available in read-only mode.
    ReadOnly,
    /// Changes state reversibly.
    Mutating,
    /// Deletes data; never `allow` by default.
    Destructive,
}

impl Safety {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ReadOnly => "read_only",
            Self::Mutating => "mutating",
            Self::Destructive => "destructive",
        }
    }

    /// Whether the command is visible to an agent in `--read-only` mode.
    pub fn available_read_only(&self) -> bool {
        matches!(self, Self::ReadOnly)
    }
}

/// What a command returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "kind", content = "arg")]
pub enum Returns {
    Unit,
    Resource(String),
    List(String),
    Scalar(FieldType),
}

impl Returns {
    pub fn rust_type(&self) -> String {
        match self {
            Self::Unit => "()".into(),
            Self::Resource(name) => naming::to_pascal(name),
            Self::List(name) => format!("Vec<{}>", naming::to_pascal(name)),
            Self::Scalar(ty) => ty.rust_type("value"),
        }
    }

    pub fn ts_type(&self) -> String {
        match self {
            Self::Unit => "void".into(),
            Self::Resource(name) => naming::to_pascal(name),
            Self::List(name) => format!("{}[]", naming::to_pascal(name)),
            Self::Scalar(ty) => ty.ts_type(),
        }
    }
}

/// Where the command came from — matters for `lint:contract` and for whether a
/// generator may overwrite the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// Derived from a resource — fully generated, overwritten on `gen`.
    #[default]
    Derived,
    /// Hand-written (`#[striga::command]`) — the generator only touches the
    /// skeleton and the wiring.
    Declared,
}

/// A contract command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Command {
    /// The snake_case name: `rename_device`.
    pub name: String,
    /// The policy name: `device.update`.
    pub policy: String,
    /// The resource it concerns — `None` for commands without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    pub args: Vec<Field>,
    pub returns: Returns,
    /// The events emitted on success.
    #[serde(default)]
    pub events: Vec<String>,
    /// Whether the command leaves an audit entry. Mutations have this on
    /// `true` and the generator does not let it be turned off.
    #[serde(default)]
    pub audit: bool,
    pub safety: Safety,
    #[serde(default)]
    pub origin: Origin,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
}

impl Command {
    /// A CRUD command derived from a resource.
    pub fn for_resource(resource: &Resource, action: Action) -> Self {
        let snake = resource.snake();
        let name = match action {
            Action::List => format!("{}_{}", action.verb(), resource.plural_snake()),
            _ => format!("{}_{snake}", action.verb()),
        };

        let id_arg = || -> Field {
            let mut f = Field::new("id", FieldType::Id(resource.name.clone()));
            f.doc = Some(format!("The identifier of the {} resource.", resource.name));
            f
        };

        // A mutation's arguments are the form fields; `update` takes them as
        // optional, because the command is a patch and not a record swap.
        let payload = |optional: bool| -> Vec<Field> {
            resource
                .form_fields()
                .cloned()
                .map(|mut f| {
                    if optional {
                        f.optional = true;
                    }
                    f
                })
                .collect()
        };

        let (args, returns) = match action {
            Action::Create => (payload(false), Returns::Resource(resource.name.clone())),
            Action::Read => (vec![id_arg()], Returns::Resource(resource.name.clone())),
            Action::Update => {
                let mut args = vec![id_arg()];
                args.extend(payload(true));
                (args, Returns::Resource(resource.name.clone()))
            }
            Action::Delete => (vec![id_arg()], Returns::Unit),
            Action::List => (Vec::new(), Returns::List(resource.name.clone())),
        };

        let events = match action {
            Action::Create => vec![format!("{}Created", naming::to_pascal(&resource.name))],
            Action::Update => vec![format!("{}Changed", naming::to_pascal(&resource.name))],
            Action::Delete => vec![format!("{}Deleted", naming::to_pascal(&resource.name))],
            Action::Read | Action::List => Vec::new(),
        };

        let safety = action.safety();
        Self {
            name,
            policy: resource.policy(action),
            resource: Some(resource.name.clone()),
            action: Some(action),
            args,
            returns,
            events,
            audit: safety != Safety::ReadOnly,
            safety,
            origin: Origin::Derived,
            doc: None,
        }
    }

    /// The MCP tool name.
    ///
    /// The same as the command name: an agent and a human talk about the same
    /// thing using the same word, which is a precondition for a readable audit
    /// trail.
    pub fn mcp_tool_name(&self) -> &str {
        &self.name
    }

    /// The CLI subcommand name: `striga device:update`.
    pub fn cli_name(&self) -> String {
        match (&self.resource, self.action) {
            (Some(resource), Some(action)) => {
                format!("{}:{}", naming::to_snake(resource), action.as_str())
            }
            _ => naming::to_kebab(&self.name),
        }
    }

    /// The HTTP route path for a command derived from a resource.
    pub fn http_path(&self, resource: &Resource) -> String {
        match self.action {
            Some(Action::Create) | Some(Action::List) | None => resource.route_base(),
            Some(_) => format!("{}/{{id}}", resource.route_base()),
        }
    }

    /// The handler function name in generated code.
    pub fn handler_ident(&self) -> String {
        naming::rust_ident(&naming::to_snake(&self.name))
    }

    /// The typed TS client method.
    pub fn ts_method(&self) -> String {
        naming::to_camel(&self.name)
    }

    pub fn validate(&self) -> Result<()> {
        if !naming::is_snake_ident(&self.name) {
            return Err(ContractError::InvalidCommandName {
                name: self.name.clone(),
            });
        }
        for arg in &self.args {
            arg.validate_sync()?;
        }
        Ok(())
    }
}

/// An event emitted by a command and written to the sync log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Event {
    /// The PascalCase name: `DeviceChanged`.
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[serde(default)]
    pub fields: Vec<Field>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
}

impl Event {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            resource: None,
            fields: Vec::new(),
            doc: None,
        }
    }

    /// The events derived from a resource: `*Created`, `*Changed`, `*Deleted`.
    pub fn for_resource(resource: &Resource) -> Vec<Self> {
        resource
            .events()
            .into_iter()
            .map(|name| {
                let mut event = Self::new(name);
                event.resource = Some(resource.name.clone());
                let mut id = Field::new("id", FieldType::Id(resource.name.clone()));
                id.doc = Some("The identifier of the affected resource.".into());
                event.fields = vec![id];
                event
            })
            .collect()
    }

    /// The event type on the wire: `device.changed`
    /// (docs/03-architecture.md §5 — one event envelope).
    pub fn wire_type(&self) -> String {
        let snake = naming::to_snake(&self.name);
        match self.resource.as_ref() {
            Some(resource) => {
                let prefix = naming::to_snake(resource);
                let suffix = snake.strip_prefix(&format!("{prefix}_")).unwrap_or(&snake);
                format!("{prefix}.{suffix}")
            }
            None => snake.replace('_', "."),
        }
    }

    pub fn validate(&self) -> Result<()> {
        if !naming::is_pascal_ident(&self.name) {
            return Err(ContractError::InvalidResourceName {
                name: self.name.clone(),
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
        Resource::scaffold(
            "Device",
            parse_fields(["name:string#", "enabled:bool", "items:has_many(Item)"]).unwrap(),
        )
    }

    #[test]
    fn create_takes_the_form_fields_and_returns_the_resource() {
        let cmd = Command::for_resource(&device(), Action::Create);
        assert_eq!(cmd.name, "create_device");
        assert_eq!(cmd.policy, "device.create");
        let names: Vec<&str> = cmd.args.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, vec!["name", "enabled"]);
        assert_eq!(cmd.returns, Returns::Resource("Device".into()));
        assert_eq!(cmd.events, vec!["DeviceCreated"]);
        assert_eq!(cmd.safety, Safety::Mutating);
        assert!(cmd.audit);
    }

    #[test]
    fn update_is_a_patch_so_its_fields_are_optional() {
        let cmd = Command::for_resource(&device(), Action::Update);
        assert_eq!(cmd.args[0].name, "id");
        assert!(!cmd.args[0].optional, "id is required");
        assert!(cmd.args[1..].iter().all(|a| a.optional));
        assert_eq!(cmd.events, vec!["DeviceChanged"]);
    }

    #[test]
    fn delete_is_destructive_and_returns_nothing() {
        let cmd = Command::for_resource(&device(), Action::Delete);
        assert_eq!(cmd.safety, Safety::Destructive);
        assert!(!cmd.safety.available_read_only());
        assert_eq!(cmd.returns, Returns::Unit);
    }

    #[test]
    fn reads_are_not_audited_and_work_read_only() {
        for action in [Action::Read, Action::List] {
            let cmd = Command::for_resource(&device(), action);
            assert_eq!(cmd.safety, Safety::ReadOnly);
            assert!(!cmd.audit);
            assert!(cmd.events.is_empty());
            assert!(cmd.safety.available_read_only());
        }
    }

    #[test]
    fn list_uses_the_plural_and_takes_no_arguments() {
        let cmd = Command::for_resource(&device(), Action::List);
        assert_eq!(cmd.name, "list_devices");
        assert!(cmd.args.is_empty());
        assert_eq!(cmd.returns, Returns::List("Device".into()));
        assert_eq!(cmd.returns.ts_type(), "Device[]");
    }

    #[test]
    fn computes_the_transport_surface() {
        let resource = device();
        let create = Command::for_resource(&resource, Action::Create);
        let update = Command::for_resource(&resource, Action::Update);

        assert_eq!(create.http_path(&resource), "/api/devices");
        assert_eq!(update.http_path(&resource), "/api/devices/{id}");
        assert_eq!(create.cli_name(), "device:create");
        assert_eq!(create.ts_method(), "createDevice");
        assert_eq!(create.mcp_tool_name(), "create_device");
    }

    #[test]
    fn events_have_a_wire_type() {
        let events = Event::for_resource(&device());
        let wire: Vec<String> = events.iter().map(|e| e.wire_type()).collect();
        assert_eq!(
            wire,
            vec!["device.created", "device.changed", "device.deleted"]
        );
        assert!(events.iter().all(|e| e.fields[0].name == "id"));
    }
}
