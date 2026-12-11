//! The contract — the root of the model and the only entry point for generators.
//!
//! The contract is the *source of truth* (docs/02-decisions.md D1): everything
//! else is computed from it. That is why this type is serializable, hashable
//! and validates itself — `striga lint:contract` has no other way to tell
//! whether the artifacts in the repo match the contract.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::command::{Command, Event, Origin, Safety};
use crate::error::{ContractError, Result};
use crate::resource::Resource;

/// A policy declaration derived from the commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PolicyDecl {
    /// `device.update`
    pub name: String,
    pub safety: Safety,
    /// The commands that go through this policy.
    pub commands: Vec<String>,
}

/// The application contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Contract {
    /// The application name — it enters `AGENTS.md`, OpenAPI and the MCP manifest.
    pub app: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default)]
    pub resources: Vec<Resource>,
    /// Commands declared by hand; CRUD commands are computed from the resources.
    #[serde(default)]
    pub commands: Vec<Command>,
    /// Events declared by hand; resource events are computed.
    #[serde(default)]
    pub events: Vec<Event>,
}

impl Contract {
    pub fn new(app: impl Into<String>) -> Self {
        Self {
            app: app.into(),
            version: None,
            resources: Vec::new(),
            commands: Vec::new(),
            events: Vec::new(),
        }
    }

    /// Adds a resource, rejecting a duplicate.
    pub fn add_resource(&mut self, resource: Resource) -> Result<()> {
        if self.resource(&resource.name).is_some() {
            return Err(ContractError::DuplicateResource {
                name: resource.name,
            });
        }
        resource.validate()?;
        self.resources.push(resource);
        Ok(())
    }

    /// Adds a command declared by hand.
    pub fn add_command(&mut self, command: Command) -> Result<()> {
        if self.all_commands().iter().any(|c| c.name == command.name) {
            return Err(ContractError::DuplicateCommand { name: command.name });
        }
        command.validate()?;
        self.commands.push(command);
        Ok(())
    }

    pub fn add_event(&mut self, event: Event) -> Result<()> {
        if self.all_events().iter().any(|e| e.name == event.name) {
            return Err(ContractError::DuplicateEvent { name: event.name });
        }
        event.validate()?;
        self.events.push(event);
        Ok(())
    }

    pub fn resource(&self, name: &str) -> Option<&Resource> {
        self.resources.iter().find(|r| r.name == name)
    }

    /// Every command: those derived from resources plus those declared.
    ///
    /// The order is stable (resources in declaration order, actions in
    /// `Action::ALL` order), because it enters the generator snapshots.
    pub fn all_commands(&self) -> Vec<Command> {
        let mut out: Vec<Command> = self.resources.iter().flat_map(Resource::commands).collect();
        out.extend(self.commands.iter().cloned());
        out
    }

    /// Every event: those derived from resources plus those declared.
    pub fn all_events(&self) -> Vec<Event> {
        let mut out: Vec<Event> = self
            .resources
            .iter()
            .flat_map(Event::for_resource)
            .collect();
        out.extend(self.events.iter().cloned());
        out
    }

    /// Policies with their safety classification — the input for
    /// `striga-policy` and for `ai:tools`.
    pub fn policies(&self) -> Vec<PolicyDecl> {
        let mut out: Vec<PolicyDecl> = Vec::new();
        for command in self.all_commands() {
            match out.iter_mut().find(|p| p.name == command.policy) {
                Some(existing) => {
                    // A policy is as cautious as its most dangerous command.
                    existing.safety = existing.safety.max(command.safety);
                    existing.commands.push(command.name);
                }
                None => out.push(PolicyDecl {
                    name: command.policy.clone(),
                    safety: command.safety,
                    commands: vec![command.name],
                }),
            }
        }
        out
    }

    /// The commands visible to an agent in a given mode.
    pub fn mcp_tools(&self, read_only: bool) -> Vec<Command> {
        self.all_commands()
            .into_iter()
            .filter(|c| !read_only || c.safety.available_read_only())
            .collect()
    }

    /// Whether the contract needs a CRDT backend (a Phase 4 decision).
    pub fn needs_crdt_backend(&self) -> bool {
        self.resources.iter().any(Resource::needs_crdt_backend)
    }

    /// Every i18n key — the generator appends them to *all* dictionaries at
    /// once, because a missing key is a compile error
    /// (docs/06-cli.md §7).
    pub fn i18n_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self
            .resources
            .iter()
            .flat_map(Resource::i18n_keys)
            .collect();
        keys.sort();
        keys.dedup();
        keys
    }

    /// The contract hash — the basis of `striga lint:contract`.
    ///
    /// Computed from a canonical serialization of the model, not from the text
    /// of the source files: reformatting `src/resources/*.rs` does not change
    /// the contract, changing the type of a field does.
    pub fn hash(&self) -> String {
        let canonical = serde_json::to_vec(self).expect("the contract is serializable");
        blake3::hash(&canonical).to_hex().to_string()
    }

    /// The header that fully generated files get.
    pub fn generated_header(&self) -> String {
        format!(
            "@generated by striga — do not edit (contract {})",
            &self.hash()[..16]
        )
    }

    /// Checks the consistency of the whole contract.
    ///
    /// The most important check is relations: a `belongs_to(Project)` field
    /// with no `Project` resource would pass codegen and blow up only at the
    /// migration.
    pub fn validate(&self) -> Result<()> {
        let mut seen: Vec<&str> = Vec::with_capacity(self.resources.len());
        for resource in &self.resources {
            if seen.contains(&resource.name.as_str()) {
                return Err(ContractError::DuplicateResource {
                    name: resource.name.clone(),
                });
            }
            seen.push(&resource.name);
            resource.validate()?;

            for (field, target) in resource.relation_targets() {
                if self.resource(target).is_none() {
                    return Err(ContractError::UnknownRelationTarget {
                        resource: resource.name.clone(),
                        field: field.name.clone(),
                        target: target.to_string(),
                    });
                }
            }
        }

        let commands = self.all_commands();
        let mut command_names: Vec<&str> = Vec::with_capacity(commands.len());
        for command in &commands {
            if command_names.contains(&command.name.as_str()) {
                return Err(ContractError::DuplicateCommand {
                    name: command.name.clone(),
                });
            }
            command_names.push(&command.name);
            command.validate()?;
        }

        let events = self.all_events();
        let mut event_names: Vec<&str> = Vec::with_capacity(events.len());
        for event in &events {
            if event_names.contains(&event.name.as_str()) {
                return Err(ContractError::DuplicateEvent {
                    name: event.name.clone(),
                });
            }
            event_names.push(&event.name);
            event.validate()?;
        }

        for command in &commands {
            for emitted in &command.events {
                if !event_names.contains(&emitted.as_str()) {
                    return Err(ContractError::UnknownCommandEvent {
                        command: command.name.clone(),
                        event: emitted.clone(),
                    });
                }
            }
        }

        Ok(())
    }

    /// The commands the generator treats as fully generated.
    pub fn derived_commands(&self) -> Vec<Command> {
        self.all_commands()
            .into_iter()
            .filter(|c| c.origin == Origin::Derived)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{Action, Returns};
    use crate::field::{Field, FieldType};
    use crate::spec::parse_fields;

    fn contract() -> Contract {
        let mut c = Contract::new("demo-notes");
        c.add_resource(Resource::scaffold(
            "Project",
            parse_fields(["name:string#"]).unwrap(),
        ))
        .unwrap();
        c.add_resource(
            Resource::scaffold(
                "Device",
                parse_fields([
                    "name:string#",
                    "volume:u8@max",
                    "project:belongs_to(Project)",
                ])
                .unwrap(),
            )
            .with_tenant("workspace"),
        )
        .unwrap();
        c
    }

    #[test]
    fn validates_a_correct_contract() {
        contract().validate().unwrap();
    }

    #[test]
    fn computes_commands_from_resources() {
        let c = contract();
        let names: Vec<String> = c.all_commands().into_iter().map(|cmd| cmd.name).collect();
        assert_eq!(names.len(), 10, "five actions on two resources");
        assert!(names.contains(&"create_device".to_string()));
        assert!(names.contains(&"list_projects".to_string()));
    }

    #[test]
    fn a_policy_is_as_cautious_as_its_most_dangerous_command() {
        let mut c = Contract::new("app");
        let resource = Resource::scaffold("Device", parse_fields(["name:string"]).unwrap());
        c.add_resource(resource).unwrap();

        // A hand-written command wired into the `device.read` policy, but destructive.
        let mut purge = Command::for_resource(c.resource("Device").unwrap(), Action::Delete);
        purge.name = "purge_devices".into();
        purge.policy = "device.read".into();
        purge.origin = Origin::Declared;
        purge.args.clear();
        purge.returns = Returns::Unit;
        c.add_command(purge).unwrap();

        let read = c
            .policies()
            .into_iter()
            .find(|p| p.name == "device.read")
            .unwrap();
        assert_eq!(read.safety, Safety::Destructive);
        assert_eq!(read.commands.len(), 2);
    }

    #[test]
    fn read_only_mode_hides_mutations() {
        let c = contract();
        let tools = c.mcp_tools(true);
        assert!(tools.iter().all(|t| t.safety == Safety::ReadOnly));
        assert_eq!(tools.len(), 4, "get + list on two resources");
        assert_eq!(c.mcp_tools(false).len(), 10);
    }

    #[test]
    fn rejects_a_relation_to_an_unknown_resource() {
        let mut c = Contract::new("app");
        c.add_resource(Resource::scaffold(
            "Device",
            parse_fields(["project:belongs_to(Project)"]).unwrap(),
        ))
        .unwrap();
        assert!(matches!(
            c.validate().unwrap_err(),
            ContractError::UnknownRelationTarget { .. }
        ));
    }

    #[test]
    fn rejects_a_command_that_emits_an_unknown_event() {
        let mut c = contract();
        let mut cmd = Command::for_resource(c.resource("Device").unwrap(), Action::Update);
        cmd.name = "rename_device".into();
        cmd.events = vec!["DeviceRenamed".into()];
        cmd.origin = Origin::Declared;
        c.commands.push(cmd);
        assert!(matches!(
            c.validate().unwrap_err(),
            ContractError::UnknownCommandEvent { .. }
        ));
    }

    #[test]
    fn rejects_duplicates() {
        let mut c = contract();
        let dup = Resource::scaffold("Device", parse_fields(["name:string"]).unwrap());
        assert!(matches!(
            c.add_resource(dup).unwrap_err(),
            ContractError::DuplicateResource { .. }
        ));

        let existing = Command::for_resource(c.resource("Device").unwrap(), Action::Create);
        assert!(matches!(
            c.add_command(existing).unwrap_err(),
            ContractError::DuplicateCommand { .. }
        ));
    }

    #[test]
    fn hash_depends_on_content_not_on_formatting() {
        let a = contract();
        let b = contract();
        assert_eq!(a.hash(), b.hash(), "the same contract, the same hash");

        let mut changed = contract();
        changed
            .resources
            .last_mut()
            .unwrap()
            .fields
            .push(Field::new("extra", FieldType::Bool));
        assert_ne!(
            a.hash(),
            changed.hash(),
            "changing a field changes the hash"
        );

        // The hash is stable between runs, so the `@generated` header can
        // carry it.
        assert!(a.generated_header().contains(&a.hash()[..16]));
    }

    #[test]
    fn hash_round_trips_through_json() {
        let c = contract();
        let json = serde_json::to_string(&c).unwrap();
        let back: Contract = serde_json::from_str(&json).unwrap();
        assert_eq!(c, back);
        assert_eq!(c.hash(), back.hash());
    }

    #[test]
    fn collects_i18n_keys_without_duplicates() {
        let keys = contract().i18n_keys();
        let mut sorted = keys.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(keys, sorted);
        assert!(keys.contains(&"device.name.label".to_string()));
        assert!(keys.contains(&"device.title.plural".to_string()));
    }
}
