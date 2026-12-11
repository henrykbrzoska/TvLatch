//! The permission gate: `(subject × action × resource) → verdict`
//! (docs/02-decisions.md D5).
//!
//! Bebok had a rule as a `globset` pattern over `tool(arg-text)` resolved
//! through the layers YOLO → agent → project → global → default. Striga keeps
//! the layering and adds the **subject**, so a role, a team, a service account
//! and an agent all go through one model — and therefore one audit trail and
//! one place for a security review.
//!
//! Two properties this module exists to guarantee:
//!
//! 1. **the agent and the human pass the same gate.** There is no second
//!    entry point: `striga-core` calls [`Policy::decide`] for every command,
//!    including read-only ones, because "who read this" is an audit question
//!    too;
//! 2. **a decision explains itself.** [`Decision`] carries the layer and the
//!    rule that produced it, so the audit entry answers "why was this
//!    allowed" without re-running the resolution.
//!
//! What this module deliberately does **not** do is answer [`Verdict::Ask`].
//! Who answers is an open question (docs/10-open-questions.md §1.6) and a
//! gate that guesses would be worse than one that refuses: an unanswered
//! `Ask` is an error at the call site, never a quiet `Allow`.

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

use std::fmt;
use std::path::{Path, PathBuf};

use globset::{Glob, GlobMatcher};
use serde::{Deserialize, Serialize};
use striga_contract::{Action, Safety};

pub mod subject;

pub use subject::{Subject, SubjectKind};

/// What the gate decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Allow,
    /// Needs a human answer. Not a soft `Allow`.
    Ask,
    Deny,
}

impl Verdict {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Deny => "deny",
        }
    }

    /// How restrictive the verdict is: deny > ask > allow.
    ///
    /// The order `--as <role>` intersects on (docs/19-phase2-mcp.md §4): the
    /// more restrictive of the subject's own verdict and the role's wins, so
    /// acting with a narrowed role can only ever refuse more, never less.
    pub fn restrictiveness(&self) -> u8 {
        match self {
            Self::Allow => 0,
            Self::Ask => 1,
            Self::Deny => 2,
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Some(match raw {
            "allow" => Self::Allow,
            "ask" => Self::Ask,
            "deny" => Self::Deny,
            _ => return None,
        })
    }

    /// Whether the command may run without asking anyone.
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::Allow)
    }
}

/// A rule layer, in precedence order.
///
/// The order is the type's order, not a number in a file: a layer that could
/// be renumbered by editing configuration would let a project quietly outrank
/// its organisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    /// Everything allowed for this run. Never persisted, never a file.
    Yolo,
    /// Rules attached to one agent preset.
    Agent,
    /// `policies/project.toml` — committed, reviewed with the code.
    Project,
    /// Workspace rules from the hub (Phase 4).
    Workspace,
    /// Organisation rules (Phase 5).
    Org,
    /// Derived from the contract's safety classification. Always present.
    Default,
}

impl Layer {
    /// Precedence order — the first layer with a matching rule decides.
    pub const ORDER: [Layer; 6] = [
        Layer::Yolo,
        Layer::Agent,
        Layer::Project,
        Layer::Workspace,
        Layer::Org,
        Layer::Default,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Yolo => "yolo",
            Self::Agent => "agent",
            Self::Project => "project",
            Self::Workspace => "workspace",
            Self::Org => "org",
            Self::Default => "default",
        }
    }

    /// The file a layer is read from and written to, if it has one.
    ///
    /// `Yolo` has none on purpose: a rule that survives the run it was meant
    /// for is not a yolo rule, it is a hole nobody remembers opening.
    pub fn file_name(&self) -> Option<&'static str> {
        Some(match self {
            Self::Yolo | Self::Default => return None,
            Self::Agent => "agent.toml",
            Self::Project => "project.toml",
            Self::Workspace => "workspace.toml",
            Self::Org => "org.toml",
        })
    }
}

/// One rule: a pattern triple and the verdict it produces.
///
/// The patterns are globs, so `agent:*` covers every agent and `*` covers
/// every subject. Patterns rather than exact names because the useful rules
/// are about *classes* of actor — "no agent deletes anything" is one rule,
/// not one per agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    /// Matched against `kind:id`, e.g. `human:henryk`, `agent:claude`.
    pub subject: String,
    /// Matched against the action name: `create`, `read`, `update`, `delete`,
    /// `list`, or `*`.
    pub action: String,
    /// Matched against the resource name (`Note`) — `*` for any.
    pub resource: String,
    pub verdict: Verdict,
    /// Why the rule exists. Ends up in the audit entry, so it is worth filling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl Rule {
    pub fn new(
        subject: impl Into<String>,
        action: impl Into<String>,
        resource: impl Into<String>,
        verdict: Verdict,
    ) -> Self {
        Self {
            subject: subject.into(),
            action: action.into(),
            resource: resource.into(),
            verdict,
            reason: None,
        }
    }

    pub fn because(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// The rule as one line — the form that goes into the audit entry.
    pub fn as_line(&self) -> String {
        format!(
            "{} {} {} -> {}",
            self.subject,
            self.action,
            self.resource,
            self.verdict.as_str()
        )
    }

    fn compile(&self) -> Result<CompiledRule> {
        Ok(CompiledRule {
            subject: glob(&self.subject)?,
            action: glob(&self.action)?,
            resource: glob(&self.resource)?,
            rule: self.clone(),
        })
    }
}

fn glob(pattern: &str) -> Result<GlobMatcher> {
    Ok(Glob::new(pattern)
        .map_err(|source| Error::BadPattern {
            pattern: pattern.to_string(),
            source,
        })?
        .compile_matcher())
}

#[derive(Debug, Clone)]
struct CompiledRule {
    subject: GlobMatcher,
    action: GlobMatcher,
    resource: GlobMatcher,
    rule: Rule,
}

impl CompiledRule {
    fn matches(&self, request: &Request<'_>) -> bool {
        // A rule written as `role:admin` matches two ways: a subject acting
        // *as* that role (`role:admin` is its pattern target), and a subject
        // holding the role (`human:henryk` with `roles = ["admin"]`). The
        // second half is what makes a `role:admin` line in
        // `policies/project.toml` match anything at all — without it
        // `role_targets()` is dead text used by nothing but its own test.
        //
        // Matching a role is not granting through it: `--as <role>` still
        // intersects (see `decide_with_role`), so a role rule can only ever
        // take part in narrowing, never silently widen.
        (self.subject.is_match(request.subject.as_pattern_target())
            || request
                .subject
                .role_targets()
                .iter()
                .any(|target| self.subject.is_match(target)))
            && self.action.is_match(request.action.as_str())
            && self.resource.is_match(request.resource)
    }
}

/// What the gate is being asked about.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    pub subject: &'a Subject,
    pub action: Action,
    /// The resource name from the contract, e.g. `Note`.
    pub resource: &'a str,
    /// The policy name, e.g. `note.delete` — carried for the audit entry.
    pub policy: &'a str,
    pub safety: Safety,
}

/// The gate's answer, together with what produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub verdict: Verdict,
    pub layer: Layer,
    /// The rule as text, or `None` when the default layer answered from the
    /// safety classification.
    pub rule: Option<String>,
    pub reason: Option<String>,
}

impl Decision {
    /// One line for the audit entry and for `striga` output.
    pub fn explain(&self) -> String {
        let mut out = format!("{} ({})", self.verdict.as_str(), self.layer.as_str());
        if let Some(rule) = &self.rule {
            out.push_str(&format!(": {rule}"));
        }
        if let Some(reason) = &self.reason {
            out.push_str(&format!(" — {reason}"));
        }
        out
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("`{pattern}` is not a valid rule pattern: {source}")]
    BadPattern {
        pattern: String,
        source: globset::Error,
    },
    #[error("failed to read the policy layer at {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("the policy layer at {path} is not valid TOML: {source}")]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("failed to write the policy layer at {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("layer `{0}` has no file of its own, so a rule cannot be persisted into it")]
    NotPersistable(&'static str),
}

pub type Result<T> = std::result::Result<T, Error>;

/// The contents of one layer file.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleFile {
    #[serde(default, rename = "rule")]
    pub rules: Vec<Rule>,
}

/// The gate.
#[derive(Debug, Default)]
pub struct Policy {
    /// Compiled rules per layer, in [`Layer::ORDER`].
    layers: Vec<(Layer, Vec<CompiledRule>)>,
    /// Where `persist_always_allow` writes.
    dir: Option<PathBuf>,
}

impl Policy {
    /// A gate with no rules above the default layer.
    ///
    /// Not the same thing as "allow everything": the default layer still
    /// answers from the contract's safety classification, so a destructive
    /// command asks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads every layer file that exists in `dir`.
    ///
    /// A missing file is an empty layer, not an error: a project without
    /// workspace rules is the normal case, and inventing a file for it would
    /// mean a file nobody wrote.
    pub fn load(dir: impl AsRef<Path>) -> Result<Self> {
        let dir = dir.as_ref();
        let mut policy = Self {
            layers: Vec::new(),
            dir: Some(dir.to_path_buf()),
        };

        for layer in Layer::ORDER {
            let Some(name) = layer.file_name() else {
                continue;
            };
            let path = dir.join(name);
            let raw = match std::fs::read_to_string(&path) {
                Ok(raw) => raw,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                Err(source) => return Err(Error::Read { path, source }),
            };
            let file: RuleFile =
                toml::from_str(&raw).map_err(|source| Error::Parse { path, source })?;
            policy.set_layer(layer, file.rules)?;
        }

        Ok(policy)
    }

    /// Replaces a layer's rules.
    pub fn set_layer(&mut self, layer: Layer, rules: Vec<Rule>) -> Result<&mut Self> {
        let compiled: Result<Vec<CompiledRule>> = rules.iter().map(Rule::compile).collect();
        let compiled = compiled?;
        self.layers.retain(|(existing, _)| *existing != layer);
        self.layers.push((layer, compiled));
        self.layers.sort_by_key(|(layer, _)| *layer);
        Ok(self)
    }

    /// Turns on the yolo layer for this run.
    ///
    /// Logged at `warn`, because an allow-everything layer that nobody
    /// notices is how a permission model stops meaning anything.
    pub fn yolo(&mut self) -> Result<&mut Self> {
        tracing::warn!(
            "policy: the `yolo` layer is on — every command is allowed for this run and no rule is persisted"
        );
        self.set_layer(
            Layer::Yolo,
            vec![Rule::new("*", "*", "*", Verdict::Allow).because("the `yolo` layer is on")],
        )
    }

    pub fn rules(&self, layer: Layer) -> Vec<&Rule> {
        self.layers
            .iter()
            .find(|(existing, _)| *existing == layer)
            .map(|(_, rules)| rules.iter().map(|compiled| &compiled.rule).collect())
            .unwrap_or_default()
    }

    /// The layers that actually carry a rule — what `doctor` reports.
    pub fn loaded_layers(&self) -> Vec<Layer> {
        self.layers
            .iter()
            .filter(|(_, rules)| !rules.is_empty())
            .map(|(layer, _)| *layer)
            .collect()
    }

    /// One line naming the policy actually in force
    /// (docs/03-architecture.md §5 — report the path taken).
    pub fn report(&self) -> String {
        let loaded = self.loaded_layers();
        if loaded.is_empty() {
            return "policy: no rule layers loaded; the default layer allows reads and mutations and asks on destructive commands".into();
        }
        format!(
            "policy: layers {} loaded ({} rules), plus the default layer from the contract",
            loaded
                .iter()
                .map(|l| l.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            loaded.iter().map(|l| self.rules(*l).len()).sum::<usize>(),
        )
    }

    /// Resolves one request.
    ///
    /// The first matching rule in the highest-precedence layer wins; within a
    /// layer, the first rule in file order wins, so a file reads top-down the
    /// way its author meant it.
    pub fn decide(&self, request: &Request<'_>) -> Decision {
        for (layer, rules) in &self.layers {
            if let Some(hit) = rules.iter().find(|rule| rule.matches(request)) {
                return Decision {
                    verdict: hit.rule.verdict,
                    layer: *layer,
                    rule: Some(hit.rule.as_line()),
                    reason: hit.rule.reason.clone(),
                };
            }
        }
        Self::default_decision(request.safety)
    }

    /// Resolves one request under a narrowed role (docs/19-phase2-mcp.md §4,
    /// recommendation 3: intersection).
    ///
    /// The verdict is the more restrictive of the subject's own and the
    /// role's (deny > ask > allow), evaluated as two independent `decide`
    /// calls. A role rule can therefore only ever narrow: a subject denied
    /// stays denied even when the role would allow, and a subject allowed is
    /// still stopped when the role denies. The returned decision is the one
    /// that refused, so the audit entry answers "which half said no".
    pub fn decide_with_role(&self, request: &Request<'_>, role: &str) -> Decision {
        let own = self.decide(request);
        let role_subject = Subject::new(SubjectKind::Role, role);
        let as_role = self.decide(&Request {
            subject: &role_subject,
            action: request.action,
            resource: request.resource,
            policy: request.policy,
            safety: request.safety,
        });
        if as_role.verdict.restrictiveness() > own.verdict.restrictiveness() {
            as_role
        } else {
            own
        }
    }

    /// The default layer: the verdict implied by the safety classification.
    ///
    /// `destructive` is **not** allowed here (docs/06-cli.md §4). A project
    /// that wants local deletes writes that rule down in
    /// `policies/project.toml`, where a reviewer sees it — which is also what
    /// "always allow" produces.
    pub fn default_decision(safety: Safety) -> Decision {
        let (verdict, reason) = match safety {
            Safety::ReadOnly => (Verdict::Allow, "read-only commands are allowed by default"),
            Safety::Mutating => (Verdict::Allow, "mutating commands are allowed by default"),
            Safety::Destructive => (
                Verdict::Ask,
                "destructive commands are never allowed by default — write the rule down in `policies/project.toml`",
            ),
        };
        Decision {
            verdict,
            layer: Layer::Default,
            rule: None,
            reason: Some(reason.to_string()),
        }
    }

    /// Persists "always allow" as a rule in the project layer.
    ///
    /// This is the mechanism from D5: an answer to `Ask` that only lives in
    /// the running process is an answer the next run has to ask again. The
    /// rule is appended to the file, so the file's history shows who widened
    /// what and when.
    pub fn persist_always_allow(&mut self, request: &Request<'_>) -> Result<Rule> {
        let rule = Rule::new(
            request.subject.as_pattern_target(),
            request.action.as_str(),
            request.resource,
            Verdict::Allow,
        )
        .because("always allow, answered once");
        self.persist(Layer::Project, rule.clone())?;
        Ok(rule)
    }

    /// Appends a rule to a layer's file and to the in-memory gate.
    pub fn persist(&mut self, layer: Layer, rule: Rule) -> Result<()> {
        let name = layer
            .file_name()
            .ok_or(Error::NotPersistable(layer.as_str()))?;
        let dir = self
            .dir
            .clone()
            .ok_or(Error::NotPersistable(layer.as_str()))?;
        let path = dir.join(name);

        let mut existing: Vec<Rule> = self.rules(layer).into_iter().cloned().collect();
        existing.push(rule);

        let body = render_rule_file(layer, &existing);
        std::fs::create_dir_all(&dir).map_err(|source| Error::Write {
            path: path.clone(),
            source,
        })?;
        std::fs::write(&path, body).map_err(|source| Error::Write {
            path: path.clone(),
            source,
        })?;

        self.set_layer(layer, existing)?;
        Ok(())
    }
}

/// A layer file with its header comment.
///
/// Written by hand rather than through `toml::to_string`, because the header
/// is the point: the file is read by a human during review, and a bare list of
/// rules does not say which layer it is or what outranks it.
pub fn render_rule_file(layer: Layer, rules: &[Rule]) -> String {
    let mut out = format!(
        "# Policy layer `{}` (docs/02-decisions.md D5).\n\
         #\n\
         # A rule is (subject x action x resource) -> allow | ask | deny.\n\
         # `subject` is matched against `kind:id`, so `agent:*` is every agent\n\
         # and `*` is everyone. The first matching rule in the\n\
         # highest-precedence layer wins; the order of layers is\n\
         # yolo -> agent -> project -> workspace -> org -> default.\n\
         #\n\
         # The default layer allows reads and mutations and **asks** on\n\
         # destructive commands, so a rule allowing a delete belongs here,\n\
         # where code review sees it.\n\n",
        layer.as_str()
    );

    for rule in rules {
        out.push_str("[[rule]]\n");
        out.push_str(&format!("subject = {:?}\n", rule.subject));
        out.push_str(&format!("action = {:?}\n", rule.action));
        out.push_str(&format!("resource = {:?}\n", rule.resource));
        out.push_str(&format!("verdict = {:?}\n", rule.verdict.as_str()));
        if let Some(reason) = &rule.reason {
            out.push_str(&format!("reason = {reason:?}\n"));
        }
        out.push('\n');
    }
    out
}

impl fmt::Display for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.explain())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request<'a>(subject: &'a Subject, action: Action, resource: &'a str) -> Request<'a> {
        Request {
            subject,
            action,
            resource,
            policy: "note.x",
            safety: action.safety(),
        }
    }

    #[test]
    fn the_default_layer_follows_the_safety_classification() {
        let policy = Policy::new();
        let human = Subject::human("henryk");

        for (action, expected) in [
            (Action::List, Verdict::Allow),
            (Action::Read, Verdict::Allow),
            (Action::Create, Verdict::Allow),
            (Action::Update, Verdict::Allow),
            // Never `Allow` by default (docs/06-cli.md §4).
            (Action::Delete, Verdict::Ask),
        ] {
            let decision = policy.decide(&request(&human, action, "Note"));
            assert_eq!(decision.verdict, expected, "{}", action.as_str());
            assert_eq!(decision.layer, Layer::Default);
        }
    }

    #[test]
    fn a_higher_layer_outranks_a_lower_one() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Org,
                vec![Rule::new("*", "delete", "*", Verdict::Deny)],
            )
            .unwrap();
        policy
            .set_layer(
                Layer::Project,
                vec![Rule::new("*", "delete", "*", Verdict::Allow)],
            )
            .unwrap();

        let human = Subject::human("henryk");
        let decision = policy.decide(&request(&human, Action::Delete, "Note"));
        assert_eq!(decision.verdict, Verdict::Allow);
        assert_eq!(decision.layer, Layer::Project, "project outranks org");
    }

    /// The point of the subject: one rule covers a class of actor.
    #[test]
    fn a_rule_can_name_every_agent_at_once() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![
                    Rule::new("agent:*", "delete", "*", Verdict::Deny)
                        .because("an agent does not delete data without review"),
                    Rule::new("human:*", "delete", "*", Verdict::Allow),
                ],
            )
            .unwrap();

        let agent = Subject::agent("claude");
        let denied = policy.decide(&request(&agent, Action::Delete, "Note"));
        assert_eq!(denied.verdict, Verdict::Deny);
        assert!(denied.explain().contains("without review"), "{denied}");

        let human = Subject::human("henryk");
        assert_eq!(
            policy
                .decide(&request(&human, Action::Delete, "Note"))
                .verdict,
            Verdict::Allow
        );
    }

    #[test]
    fn a_rule_can_name_one_resource() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![Rule::new("*", "*", "Invoice", Verdict::Deny)],
            )
            .unwrap();

        let human = Subject::human("henryk");
        assert_eq!(
            policy
                .decide(&request(&human, Action::Read, "Invoice"))
                .verdict,
            Verdict::Deny
        );
        assert_eq!(
            policy
                .decide(&request(&human, Action::Read, "Note"))
                .verdict,
            Verdict::Allow
        );
    }

    #[test]
    fn a_decision_explains_which_layer_and_rule_produced_it() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![
                    Rule::new("human:*", "delete", "Note", Verdict::Allow)
                        .because("single-user desktop app"),
                ],
            )
            .unwrap();

        let human = Subject::human("henryk");
        let decision = policy.decide(&request(&human, Action::Delete, "Note"));
        let line = decision.explain();
        assert!(line.contains("allow"), "{line}");
        assert!(line.contains("project"), "{line}");
        assert!(line.contains("human:* delete Note -> allow"), "{line}");
        assert!(line.contains("single-user desktop app"), "{line}");
    }

    #[test]
    fn yolo_allows_everything_and_outranks_a_denial() {
        let mut policy = Policy::new();
        policy
            .set_layer(Layer::Org, vec![Rule::new("*", "*", "*", Verdict::Deny)])
            .unwrap();
        policy.yolo().unwrap();

        let agent = Subject::agent("claude");
        let decision = policy.decide(&request(&agent, Action::Delete, "Note"));
        assert_eq!(decision.verdict, Verdict::Allow);
        assert_eq!(decision.layer, Layer::Yolo);
        // …and it has no file, so it cannot outlive the run.
        assert!(Layer::Yolo.file_name().is_none());
    }

    #[test]
    fn always_allow_persists_a_rule_that_the_next_run_reads() {
        let dir = tempdir("persist");
        let mut policy = Policy::load(&dir).unwrap();
        let human = Subject::human("henryk");

        let before = policy.decide(&request(&human, Action::Delete, "Note"));
        assert_eq!(before.verdict, Verdict::Ask);

        policy
            .persist_always_allow(&request(&human, Action::Delete, "Note"))
            .unwrap();

        let after = policy.decide(&request(&human, Action::Delete, "Note"));
        assert_eq!(after.verdict, Verdict::Allow);
        assert_eq!(after.layer, Layer::Project);

        // The next process reads the same answer from the file.
        let reloaded = Policy::load(&dir).unwrap();
        assert_eq!(
            reloaded
                .decide(&request(&human, Action::Delete, "Note"))
                .verdict,
            Verdict::Allow
        );
        // …and the answer is narrow: another resource still asks.
        assert_eq!(
            reloaded
                .decide(&request(&human, Action::Delete, "Invoice"))
                .verdict,
            Verdict::Ask
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_layer_file_round_trips() {
        let rules = vec![
            Rule::new("agent:*", "delete", "*", Verdict::Deny).because("no agent deletes"),
            Rule::new("human:henryk", "*", "*", Verdict::Allow),
        ];
        let body = render_rule_file(Layer::Project, &rules);
        let back: RuleFile = toml::from_str(&body).unwrap();

        assert_eq!(back.rules.len(), 2);
        assert_eq!(back.rules[0].verdict, Verdict::Deny);
        assert_eq!(back.rules[0].reason.as_deref(), Some("no agent deletes"));
        assert_eq!(back.rules[1].subject, "human:henryk");
        // The header says which layer the file is, for review.
        assert!(body.contains("Policy layer `project`"), "{body}");
    }

    #[test]
    fn a_missing_layer_file_is_an_empty_layer_not_an_error() {
        let dir = tempdir("missing");
        let policy = Policy::load(&dir).unwrap();
        assert!(policy.loaded_layers().is_empty());
        assert!(policy.report().contains("no rule layers loaded"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_pattern_is_rejected_when_the_layer_is_set() {
        let mut policy = Policy::new();
        let err = policy
            .set_layer(
                Layer::Project,
                vec![Rule::new("human:{", "*", "*", Verdict::Allow)],
            )
            .unwrap_err();
        assert!(format!("{err}").contains("human:{"), "{err}");
    }

    #[test]
    fn the_report_names_the_layers_in_force() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![Rule::new("*", "delete", "Note", Verdict::Allow)],
            )
            .unwrap();
        let report = policy.report();
        assert!(report.contains("project"), "{report}");
        assert!(report.contains("1 rules"), "{report}");
    }

    /// A `role:admin` line matches a subject holding the role — this is the
    /// half of the matcher `--as <role>` relies on (docs/19-phase2-mcp.md §4).
    #[test]
    fn a_role_rule_matches_a_subject_holding_the_role() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![
                    Rule::new("role:admin", "delete", "*", Verdict::Deny)
                        .because("only an admin deletes"),
                ],
            )
            .unwrap();

        let admin = Subject::human("henryk").with_roles(["admin"]);
        let denied = policy.decide(&request(&admin, Action::Delete, "Note"));
        assert_eq!(denied.verdict, Verdict::Deny);
        assert!(
            denied.explain().contains("only an admin deletes"),
            "{denied}"
        );

        // …and it does not leak onto a subject without the role.
        let other = Subject::human("ewa");
        let allowed = policy.decide(&request(&other, Action::Delete, "Note"));
        assert_eq!(allowed.verdict, Verdict::Ask, "{allowed}");
    }

    /// Intersection (deny > ask > allow): the more restrictive half wins, and
    /// the decision says which half refused.
    #[test]
    fn acting_with_a_role_intersects_the_two_verdicts() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![
                    Rule::new("human:*", "delete", "*", Verdict::Allow),
                    Rule::new("role:viewer", "delete", "*", Verdict::Deny)
                        .because("a viewer does not delete"),
                ],
            )
            .unwrap();

        let human = Subject::human("henryk");
        // The subject alone is allowed…
        assert_eq!(
            policy
                .decide(&request(&human, Action::Delete, "Note"))
                .verdict,
            Verdict::Allow
        );
        // …but with the narrower role the denial wins, and the entry names it.
        let narrowed = policy.decide_with_role(&request(&human, Action::Delete, "Note"), "viewer");
        assert_eq!(narrowed.verdict, Verdict::Deny);
        assert!(
            narrowed.explain().contains("a viewer does not delete"),
            "{narrowed}"
        );
    }

    /// A role can never widen: a denied subject stays denied even when the
    /// role would allow, and a wider role does not lift the subject's own ask.
    #[test]
    fn a_role_never_widens_what_the_subject_may_do() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![
                    Rule::new("agent:*", "delete", "*", Verdict::Deny),
                    Rule::new("role:admin", "*", "*", Verdict::Allow),
                ],
            )
            .unwrap();

        let agent = Subject::agent("claude");
        let decision = policy.decide_with_role(&request(&agent, Action::Delete, "Note"), "admin");
        assert_eq!(decision.verdict, Verdict::Deny, "{decision}");

        // The default layer asks on a destructive command; a role that allows
        // does not answer that ask for the subject.
        let human = Subject::human("henryk");
        let asked = policy.decide_with_role(&request(&human, Action::Delete, "Note"), "admin");
        assert_eq!(asked.verdict, Verdict::Ask, "{asked}");
    }

    fn tempdir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "striga-policy-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
