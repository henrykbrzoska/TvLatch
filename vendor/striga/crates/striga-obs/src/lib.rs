//! Tracing and the audit sink.
//!
//! The audit entry is not a log line. A log line is for whoever is debugging
//! now; an audit entry answers "who changed this, under which permission, and
//! what did they pass" months later, which is a corporate requirement and not
//! an add-on (docs/02-decisions.md D4). So it has a schema, it is append-only,
//! and **it carries the policy verdict** — an entry that says a command ran
//! but not why it was allowed cannot answer the question anyone actually asks.
//!
//! Redaction is driven by the contract, not by a deny-list kept here: a field
//! declared `secret:string!` is redacted because the contract says it is
//! sensitive (docs/06-cli.md §2). That is the whole reason sensitivity lives
//! in the contract — a list maintained next to the logger is a list that
//! misses the field added last week.
//!
//! This crate depends on `striga-contract` and nothing else from Striga. The
//! policy verdict arrives as text rather than as a `striga-policy` type, so
//! the audit trail does not pull the permission model into every binary that
//! only wants to write a log.

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use striga_contract::meta::{CommandMeta, ResourceMeta};

/// What replaces a sensitive value.
///
/// A fixed marker rather than removal: an entry where the key disappeared
/// cannot be told apart from one where the argument was never passed, and
/// "was a password sent at all" is a question an audit has to answer.
pub const REDACTED: &str = "[redacted]";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to write the audit entry to {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("failed to read the audit log at {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("the audit entry could not be serialized: {0}")]
    Encode(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// How the command ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "status", content = "detail")]
pub enum Outcome {
    Ok,
    /// The gate refused. The command never ran.
    Refused(String),
    /// The command ran and failed.
    Failed(String),
}

impl Outcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Refused(_) => "refused",
            Self::Failed(_) => "failed",
        }
    }
}

/// One audit entry.
///
/// Flat and self-contained on purpose: the consumer is `striga sync:audit
/// --since …` exporting CSV/JSON (docs/06-cli.md §5), and an entry that needs
/// a join against the contract to be readable is an entry that stops being
/// readable when the contract moves on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditEntry {
    /// RFC 3339, UTC.
    pub at: String,
    /// `human:henryk`, `agent:claude` — the subject's pattern target.
    pub actor: String,
    pub command: String,
    pub policy: String,
    /// `allow` | `ask` | `deny`.
    pub verdict: String,
    /// The policy layer that decided.
    pub layer: String,
    /// The rule that decided, when a rule did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    /// The affected record, when the command names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// The tenant the command ran in (docs/02-decisions.md D3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// The narrowed role the command acted with (`--as <role>`).
    ///
    /// Beside the actor, not inside it: `agent:claude` with `role: viewer`
    /// reads as what happened, while `agent:claude+viewer` would be a new
    /// subject no rule can name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// The arguments, with sensitive ones redacted.
    pub args: Value,
    pub outcome: Outcome,
}

impl AuditEntry {
    /// An entry for one command, with the arguments already redacted.
    pub fn new(
        actor: impl Into<String>,
        command: &CommandMeta,
        verdict: impl Into<String>,
        layer: impl Into<String>,
        args: Value,
    ) -> Self {
        Self {
            at: chrono::Utc::now().to_rfc3339(),
            actor: actor.into(),
            command: command.name.to_string(),
            policy: command.policy.to_string(),
            verdict: verdict.into(),
            layer: layer.into(),
            rule: None,
            reason: None,
            resource: command.resource.map(str::to_string),
            resource_id: args.get("id").and_then(Value::as_str).map(str::to_string),
            tenant: None,
            role: None,
            args: redact_args(command, args),
            outcome: Outcome::Ok,
        }
    }

    pub fn with_rule(mut self, rule: Option<String>, reason: Option<String>) -> Self {
        self.rule = rule;
        self.reason = reason;
        self
    }

    pub fn with_tenant(mut self, tenant: Option<String>) -> Self {
        self.tenant = tenant;
        self
    }

    pub fn with_role(mut self, role: Option<String>) -> Self {
        self.role = role;
        self
    }

    pub fn with_outcome(mut self, outcome: Outcome) -> Self {
        self.outcome = outcome;
        self
    }

    /// One line, for a human reading the log in a terminal.
    pub fn summary(&self) -> String {
        format!(
            "{} {} {} [{}/{}] {}",
            self.at,
            self.actor,
            self.command,
            self.verdict,
            self.layer,
            self.outcome.as_str()
        )
    }
}

impl fmt::Display for AuditEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.summary())
    }
}

/// Replaces the values of arguments the contract marks sensitive.
///
/// Driven by [`striga_contract::meta::ArgMeta::sensitive`], which comes from
/// `secret:string!` in the field mini-language. An argument the registry does
/// not know is kept: an audit that silently drops what it does not recognise
/// is an audit with a blind spot exactly where a hand-written command is.
pub fn redact_args(command: &CommandMeta, args: Value) -> Value {
    let Value::Object(map) = args else {
        return args;
    };
    let mut out = Map::with_capacity(map.len());
    for (key, value) in map {
        let sensitive = command
            .args
            .iter()
            .any(|arg| arg.name == key && arg.sensitive);
        out.insert(
            key,
            if sensitive {
                Value::String(REDACTED.into())
            } else {
                value
            },
        );
    }
    Value::Object(out)
}

/// Replaces the values of a record's sensitive fields.
///
/// Used where a record is logged rather than arguments — an event payload, a
/// `GET /config` response (docs/06-cli.md §2).
pub fn redact_record(resource: &ResourceMeta, record: Value) -> Value {
    let Value::Object(map) = record else {
        return record;
    };
    let mut out = Map::with_capacity(map.len());
    for (key, value) in map {
        let sensitive = resource.field(&key).is_some_and(|field| field.sensitive);
        out.insert(
            key,
            if sensitive {
                Value::String(REDACTED.into())
            } else {
                value
            },
        );
    }
    Value::Object(out)
}

/// Where audit entries go.
pub trait AuditSink: Send + Sync + fmt::Debug {
    /// The sink's id, reported at startup.
    fn id(&self) -> &str;

    /// Records one entry.
    ///
    /// Fallible on purpose: an audit entry that could not be written is not
    /// something to swallow — the caller decides whether that fails the
    /// command, and `striga-core` does fail it for a mutation.
    fn record(&self, entry: &AuditEntry) -> Result<()>;
}

/// An append-only JSONL file.
///
/// JSONL rather than one JSON array: appending to an array means rewriting the
/// file, and a rewrite is a chance to lose entries. One line per entry also
/// means `tail -f` works, and the export in `sync:audit` is a filter.
#[derive(Debug)]
pub struct JsonlSink {
    path: PathBuf,
    /// Serializes concurrent appends. A partially interleaved line would be
    /// an entry nobody can parse.
    lock: Mutex<()>,
}

impl JsonlSink {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the log back. For `sync:audit` and for tests.
    pub fn entries(&self) -> Result<Vec<AuditEntry>> {
        let raw = match std::fs::read_to_string(&self.path) {
            Ok(raw) => raw,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => {
                return Err(Error::Read {
                    path: self.path.clone(),
                    source,
                });
            }
        };
        raw.lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).map_err(Error::from))
            .collect()
    }
}

impl AuditSink for JsonlSink {
    fn id(&self) -> &str {
        "jsonl"
    }

    fn record(&self, entry: &AuditEntry) -> Result<()> {
        let line = serde_json::to_string(entry)?;
        let _guard = self
            .lock
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());

        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| Error::Write {
                path: self.path.clone(),
                source,
            })?;
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|source| Error::Write {
                path: self.path.clone(),
                source,
            })?;
        writeln!(file, "{line}").map_err(|source| Error::Write {
            path: self.path.clone(),
            source,
        })
    }
}

/// An in-memory sink for tests and for `striga` eval scenarios.
#[derive(Debug, Default)]
pub struct MemorySink {
    entries: Mutex<Vec<AuditEntry>>,
}

impl MemorySink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entries(&self) -> Vec<AuditEntry> {
        self.entries
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

/// An `Arc` of a sink is a sink.
///
/// `App` holds its sink behind `dyn AuditSink`, so a caller that also wants to
/// read the trail back — a test, a shell reporting on what it recorded — has
/// to share one. Without this, each of them writes its own newtype wrapper,
/// and three hand-rolled wrappers are three places to get `record`'s error
/// path wrong.
impl<T: AuditSink + ?Sized> AuditSink for std::sync::Arc<T> {
    fn id(&self) -> &str {
        (**self).id()
    }

    fn record(&self, entry: &AuditEntry) -> Result<()> {
        (**self).record(entry)
    }
}

impl AuditSink for MemorySink {
    fn id(&self) -> &str {
        "memory"
    }

    fn record(&self, entry: &AuditEntry) -> Result<()> {
        self.entries
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .push(entry.clone());
        Ok(())
    }
}

/// Initialises tracing.
///
/// Logs go to **stderr**, because stdout is the protocol
/// (docs/03-architecture.md §5): the server prints one `STRIGA_READY` line
/// there and `striga dev` parses it. A log line on stdout breaks that parse,
/// which is why `println!` in server code is a lint error.
///
/// Returns `false` if a subscriber was already installed, so calling it twice
/// is not a panic — a library that kills the process over a duplicate logger
/// is worse than one that says it did nothing.
pub fn init() -> bool {
    use tracing_subscriber::EnvFilter;

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("striga=info")),
        )
        .with_writer(std::io::stderr)
        .with_target(false)
        .try_init()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use striga_contract::command::{Action, Safety};
    use striga_contract::field::SyncStrategy;
    use striga_contract::meta::{ArgMeta, FieldMeta};

    static CREATE: CommandMeta = CommandMeta {
        name: "create_note",
        policy: "note.create",
        resource: Some("Note"),
        action: Some(Action::Create),
        safety: Safety::Mutating,
        audit: true,
        events: &["NoteCreated"],
        args: &[
            ArgMeta {
                name: "title",
                ty: "string",
                optional: false,
                sensitive: false,
                max: None,
                min: None,
            },
            ArgMeta {
                name: "token",
                ty: "string",
                optional: true,
                sensitive: true,
                max: None,
                min: None,
            },
        ],
        returns: "Note",
        doc: None,
    };

    static FIELDS: &[FieldMeta] = &[FieldMeta {
        name: "secret",
        ty: "string",
        optional: true,
        indexed: false,
        sensitive: true,
        is_id: false,
        sync: SyncStrategy::Lww,
        max: None,
    }];

    static NOTE: ResourceMeta = ResourceMeta {
        name: "Note",
        table: "notes",
        tenant: None,
        fields: FIELDS,
    };

    #[test]
    fn a_sensitive_argument_is_redacted_and_not_dropped() {
        let args = serde_json::json!({ "title": "hello", "token": "s3cret" });
        let out = redact_args(&CREATE, args);
        assert_eq!(out["title"], "hello");
        assert_eq!(out["token"], REDACTED, "the value goes, the key stays");
        assert!(
            out.get("token").is_some(),
            "whether a secret was sent at all is an audit question"
        );
    }

    #[test]
    fn an_unknown_argument_is_kept_so_the_audit_has_no_blind_spot() {
        let args = serde_json::json!({ "title": "hello", "extra": 7 });
        let out = redact_args(&CREATE, args);
        assert_eq!(out["extra"], 7);
    }

    #[test]
    fn a_sensitive_field_is_redacted_in_a_record() {
        let record = serde_json::json!({ "id": "n1", "secret": "hunter2" });
        let out = redact_record(&NOTE, record);
        assert_eq!(out["id"], "n1");
        assert_eq!(out["secret"], REDACTED);
    }

    #[test]
    fn an_entry_carries_the_policy_verdict() {
        let entry = AuditEntry::new(
            "agent:claude",
            &CREATE,
            "allow",
            "project",
            serde_json::json!({ "title": "x", "token": "s3cret" }),
        )
        .with_rule(
            Some("agent:* create Note -> allow".into()),
            Some("reviewed".into()),
        );

        assert_eq!(entry.verdict, "allow");
        assert_eq!(entry.layer, "project");
        assert_eq!(entry.policy, "note.create");
        assert_eq!(entry.resource.as_deref(), Some("Note"));
        assert_eq!(entry.args["token"], REDACTED);
        assert!(entry.summary().contains("allow/project"), "{entry}");
    }

    #[test]
    fn an_entry_records_the_affected_record_id() {
        let entry = AuditEntry::new(
            "human:local",
            &CREATE,
            "allow",
            "default",
            serde_json::json!({ "id": "n1" }),
        );
        assert_eq!(entry.resource_id.as_deref(), Some("n1"));
    }

    #[test]
    fn an_entry_records_the_narrowed_role_beside_the_actor() {
        let entry = AuditEntry::new(
            "agent:claude",
            &CREATE,
            "deny",
            "project",
            serde_json::json!({ "title": "x" }),
        )
        .with_role(Some("viewer".into()));

        assert_eq!(entry.actor, "agent:claude");
        assert_eq!(entry.role.as_deref(), Some("viewer"));

        // …and it round-trips: an old log without the field still parses.
        let json = serde_json::to_string(&entry).unwrap();
        let back: AuditEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back.role.as_deref(), Some("viewer"));

        let legacy = serde_json::json!({
            "at": entry.at,
            "actor": "agent:claude",
            "command": "create_note",
            "policy": "note.create",
            "verdict": "deny",
            "layer": "project",
            "args": {},
            "outcome": { "status": "ok" },
        });
        let back: AuditEntry = serde_json::from_value(legacy).unwrap();
        assert!(back.role.is_none());
    }

    #[test]
    fn the_jsonl_sink_appends_and_reads_back() {
        let dir = tempdir("jsonl");
        let sink = JsonlSink::new(dir.join("audit.jsonl"));
        assert!(sink.entries().unwrap().is_empty(), "missing file is empty");

        for title in ["a", "b"] {
            let entry = AuditEntry::new(
                "human:local",
                &CREATE,
                "allow",
                "default",
                serde_json::json!({ "title": title }),
            );
            sink.record(&entry).unwrap();
        }

        let entries = sink.entries().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].args["title"], "a");
        assert_eq!(entries[1].args["title"], "b");

        // Append-only: a second sink on the same path adds, never rewrites.
        let again = JsonlSink::new(dir.join("audit.jsonl"));
        again
            .record(&AuditEntry::new(
                "agent:claude",
                &CREATE,
                "deny",
                "org",
                Value::Null,
            ))
            .unwrap();
        let entries = again.entries().unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[2].verdict, "deny");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_entry_round_trips_through_json() {
        let entry = AuditEntry::new(
            "human:local",
            &CREATE,
            "ask",
            "default",
            serde_json::json!({ "title": "x" }),
        )
        .with_tenant(Some("ws-1".into()))
        .with_outcome(Outcome::Refused("needs an answer".into()));

        let json = serde_json::to_string(&entry).unwrap();
        let back: AuditEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(entry, back);
        assert_eq!(back.outcome.as_str(), "refused");
        assert_eq!(back.tenant.as_deref(), Some("ws-1"));
    }

    #[test]
    fn the_memory_sink_collects_entries_in_order() {
        let sink = MemorySink::new();
        for verdict in ["allow", "deny"] {
            sink.record(&AuditEntry::new(
                "human:local",
                &CREATE,
                verdict,
                "project",
                Value::Null,
            ))
            .unwrap();
        }
        let verdicts: Vec<String> = sink.entries().into_iter().map(|e| e.verdict).collect();
        assert_eq!(verdicts, vec!["allow", "deny"]);
    }

    /// A shared sink records through the `Arc`, so a caller that handed one to
    /// an `App` can still read the trail back.
    #[test]
    fn an_arc_of_a_sink_is_a_sink() {
        let shared = std::sync::Arc::new(MemorySink::new());
        let handed_over: Box<dyn AuditSink> = Box::new(shared.clone());
        assert_eq!(handed_over.id(), "memory");
        handed_over
            .record(&AuditEntry::new(
                "agent:test",
                &CREATE,
                "allow",
                "project",
                Value::Null,
            ))
            .unwrap();
        assert_eq!(shared.entries().len(), 1, "the original sees the entry");
    }

    fn tempdir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "striga-obs-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
