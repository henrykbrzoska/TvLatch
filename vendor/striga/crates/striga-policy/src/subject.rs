//! Who is asking.
//!
//! The subject is what Striga adds to bebok's rule model
//! (docs/02-decisions.md D5): a role, a team, a service account and an
//! **agent** all resolve through the same gate, so there is one permission
//! model, one audit log, and one place for a security review. Without the
//! subject, "the agent may not delete" is not expressible as a rule — it has
//! to be a branch in code, which is exactly the thing that gets forgotten.

use serde::{Deserialize, Serialize};

/// What kind of actor the subject is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubjectKind {
    /// A person, through the GUI or the CLI.
    Human,
    /// An AI agent — through MCP, `--ai`, or the agent loop.
    Agent,
    /// A non-interactive account: CI, a cron job, an integration.
    ServiceAccount,
    /// A role, when the rule is about the role rather than the person.
    Role,
    Team,
}

impl SubjectKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Agent => "agent",
            Self::ServiceAccount => "service",
            Self::Role => "role",
            Self::Team => "team",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Some(match raw {
            "human" => Self::Human,
            "agent" => Self::Agent,
            "service" | "service_account" => Self::ServiceAccount,
            "role" => Self::Role,
            "team" => Self::Team,
            _ => return None,
        })
    }
}

/// The actor a command runs as.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subject {
    pub kind: SubjectKind,
    pub id: String,
    /// Roles the subject holds, for rules written against a role.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
}

impl Subject {
    pub fn new(kind: SubjectKind, id: impl Into<String>) -> Self {
        Self {
            kind,
            id: id.into(),
            roles: Vec::new(),
        }
    }

    pub fn human(id: impl Into<String>) -> Self {
        Self::new(SubjectKind::Human, id)
    }

    pub fn agent(id: impl Into<String>) -> Self {
        Self::new(SubjectKind::Agent, id)
    }

    pub fn service(id: impl Into<String>) -> Self {
        Self::new(SubjectKind::ServiceAccount, id)
    }

    pub fn with_roles(mut self, roles: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.roles = roles.into_iter().map(Into::into).collect();
        self
    }

    /// The string a rule's `subject` glob is matched against: `kind:id`.
    ///
    /// One string rather than two fields, so `agent:*` is a pattern and not a
    /// special case in the matcher.
    pub fn as_pattern_target(&self) -> String {
        format!("{}:{}", self.kind.as_str(), self.id)
    }

    /// The same for each of the subject's roles, for rules written as
    /// `role:admin`.
    pub fn role_targets(&self) -> Vec<String> {
        self.roles.iter().map(|r| format!("role:{r}")).collect()
    }

    /// The actor as it appears in the audit entry.
    pub fn audit_id(&self) -> String {
        self.as_pattern_target()
    }
}

impl Default for Subject {
    /// The local desktop owner.
    ///
    /// A desktop application on a capability token has exactly one human and
    /// no identity provider (docs/12-data.md §6), so this is the honest
    /// default rather than an anonymous subject that no rule can name.
    fn default() -> Self {
        Self::human("local")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pattern_target_is_kind_and_id() {
        assert_eq!(Subject::human("henryk").as_pattern_target(), "human:henryk");
        assert_eq!(Subject::agent("claude").as_pattern_target(), "agent:claude");
        assert_eq!(Subject::service("ci").as_pattern_target(), "service:ci");
    }

    #[test]
    fn roles_get_their_own_targets() {
        let subject = Subject::human("henryk").with_roles(["admin", "reviewer"]);
        assert_eq!(subject.role_targets(), vec!["role:admin", "role:reviewer"]);
    }

    #[test]
    fn every_kind_round_trips_through_its_name() {
        for kind in [
            SubjectKind::Human,
            SubjectKind::Agent,
            SubjectKind::ServiceAccount,
            SubjectKind::Role,
            SubjectKind::Team,
        ] {
            assert_eq!(SubjectKind::parse(kind.as_str()), Some(kind));
        }
    }

    #[test]
    fn the_default_subject_is_the_local_desktop_owner() {
        assert_eq!(Subject::default().as_pattern_target(), "human:local");
    }
}
