//! The dispatch pipeline.
//!
//! ```text
//! command → policy gate → handler → repo (tenant guard) → audit
//! ```
//!
//! This is the invariant from docs/03-architecture.md §4 expressed as code
//! rather than as a convention: [`App::dispatch`] is the only way to reach a
//! [`Backend`], the backend is private to the `App`, and the gate runs before
//! the backend is touched. An AI agent, the CLI, the GUI and a teammate
//! therefore leave the same trace, because there is no second path for any of
//! them to take.
//!
//! Two decisions worth stating, because both could reasonably have gone the
//! other way:
//!
//! 1. **a read is gated too.** "Who read this" is an audit question in every
//!    organisation that has an auditor. Reads are not *written* to the audit
//!    sink (that would bury the mutations in noise), but they do pass the
//!    gate, so `deny` on a resource means deny;
//! 2. **a mutation whose audit entry cannot be written fails.** An audit that
//!    is best-effort is an audit that is absent exactly when something went
//!    wrong. The order is therefore: gate, mutate, record — and a failure to
//!    record surfaces as an error even though the data changed, because a
//!    silent gap is worse than a loud one.

use serde_json::{Map, Value};
use striga_contract::command::Action;
use striga_contract::meta::{CommandMeta, Registry, ResourceMeta};
use striga_obs::{AuditEntry, AuditSink, Outcome};
use striga_policy::{Policy, Request, Verdict};

use crate::backend::{Backend, require_string};
use crate::ctx::Ctx;
use crate::error::{Error, Result};

/// The runtime: a registry, a backend, a gate and an audit sink.
#[derive(Debug)]
pub struct App {
    registry: &'static Registry,
    backend: Box<dyn Backend>,
    policy: Policy,
    audit: Box<dyn AuditSink>,
}

/// Assembles an [`App`] from named parts.
///
/// Four positional arguments are four chances to transpose two of them, but
/// that is not why this type exists. It exists because the plan attaches the
/// agent runtime with one `.with_agent()` on the builder
/// (docs/05-ai-first.md §3), and `striga-core` must not learn what an agent is
/// — the dependency direction is one-way (docs/03-architecture.md §2). So the
/// hook is an extension trait in `striga-agent` implemented **on this type**,
/// and this crate stays agent-free: it offers an attachment point and nothing
/// about what attaches.
///
/// Nothing here is optional. A missing part is an error that names it, because
/// the part most tempting to default is the audit sink and an `App` without
/// one allows mutations while recording none.
#[derive(Debug)]
pub struct AppBuilder {
    registry: &'static Registry,
    backend: Option<Box<dyn Backend>>,
    policy: Option<Policy>,
    audit: Option<Box<dyn AuditSink>>,
}

impl AppBuilder {
    pub fn backend(mut self, backend: Box<dyn Backend>) -> Self {
        self.backend = Some(backend);
        self
    }

    pub fn policy(mut self, policy: Policy) -> Self {
        self.policy = Some(policy);
        self
    }

    pub fn audit(mut self, audit: Box<dyn AuditSink>) -> Self {
        self.audit = Some(audit);
        self
    }

    /// The registry the `App` will carry.
    ///
    /// Exposed so a caller that attaches something registry-shaped — an agent
    /// building its tool list — can read it without having built the `App`
    /// first.
    pub fn registry(&self) -> &'static Registry {
        self.registry
    }

    pub fn build(self) -> Result<App> {
        Ok(App::new(
            self.registry,
            self.backend.ok_or(Error::Incomplete { part: "backend" })?,
            self.policy.ok_or(Error::Incomplete { part: "policy" })?,
            self.audit.ok_or(Error::Incomplete { part: "audit sink" })?,
        ))
    }
}

impl App {
    pub fn new(
        registry: &'static Registry,
        backend: Box<dyn Backend>,
        policy: Policy,
        audit: Box<dyn AuditSink>,
    ) -> Self {
        Self {
            registry,
            backend,
            policy,
            audit,
        }
    }

    /// The named-argument form of [`App::new`], and the attachment point
    /// `.with_agent()` hangs off (docs/05-ai-first.md §3).
    pub fn builder(registry: &'static Registry) -> AppBuilder {
        AppBuilder {
            registry,
            backend: None,
            policy: None,
            audit: None,
        }
    }

    pub fn registry(&self) -> &'static Registry {
        self.registry
    }

    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    pub fn policy_mut(&mut self) -> &mut Policy {
        &mut self.policy
    }

    /// The backend, for `db:*` and for `doctor` — read-only access to what it
    /// says about itself, not to its operations.
    pub fn backend_id(&self) -> &str {
        self.backend.id()
    }

    /// The audit sink, for callers that act beside `dispatch` and still have
    /// to leave a trail — the agent's file tools. Read-only access: recording
    /// through it is the same `record` every `dispatch` uses, so a file-tool
    /// entry cannot be shaped differently from a command entry.
    pub fn audit(&self) -> &dyn AuditSink {
        &*self.audit
    }

    /// The lines a process prints at startup.
    ///
    /// Every optional backend reports the path it actually took
    /// (docs/03-architecture.md §5). Three lines rather than one, because
    /// "which store", "which policy" and "where the audit goes" are three
    /// independent things to get wrong.
    pub fn report(&self) -> Vec<String> {
        vec![
            self.backend.report(),
            self.policy.report(),
            format!("audit: sink `{}`", self.audit.id()),
        ]
    }

    /// Runs one command.
    pub async fn dispatch(&self, ctx: &Ctx, command: &str, args: Value) -> Result<Value> {
        let meta = self
            .registry
            .command(command)
            .ok_or_else(|| Error::UnknownCommand(command.to_string()))?;
        let action = meta
            .action
            .ok_or_else(|| Error::NotCrud(command.to_string()))?;
        let resource_name = meta
            .resource
            .ok_or_else(|| Error::NotCrud(command.to_string()))?;
        let resource =
            self.registry
                .resource(resource_name)
                .ok_or_else(|| Error::UnknownResource {
                    command: command.to_string(),
                    resource: resource_name.to_string(),
                })?;

        let args = normalise_args(args);

        // ── the gate ────────────────────────────────────────────────────────
        // `--as <role>` intersects here, inside `dispatch`, so a refusal
        // through a role is audited exactly like any other refusal: there is
        // no second path that could forget the entry.
        let request = Request {
            subject: &ctx.subject,
            action,
            resource: resource.name,
            policy: meta.policy,
            safety: meta.safety,
        };
        let decision = match &ctx.role {
            Some(role) => self.policy.decide_with_role(&request, role),
            None => self.policy.decide(&request),
        };

        if decision.verdict != Verdict::Allow {
            let error = match decision.verdict {
                Verdict::Deny => Error::Denied {
                    command: command.to_string(),
                    decision: decision.explain(),
                },
                // `Ask` is not degraded to either answer
                // (docs/10-open-questions.md §1.6).
                _ => Error::NeedsAnswer {
                    command: command.to_string(),
                    decision: decision.explain(),
                },
            };

            // A refusal of a mutation is itself worth recording: "the agent
            // tried to delete this" is the entry a security review looks for.
            if meta.audit {
                let entry = self
                    .entry(ctx, meta, &decision, &args)
                    .with_outcome(Outcome::Refused(decision.explain()));
                self.audit.record(&entry)?;
            }
            return Err(error);
        }

        // ── the repository ──────────────────────────────────────────────────
        let outcome = self.run(ctx, action, resource, &args).await;

        // ── the audit entry ─────────────────────────────────────────────────
        if meta.audit {
            let entry = self
                .entry(ctx, meta, &decision, &args)
                .with_outcome(match &outcome {
                    Ok(_) => Outcome::Ok,
                    Err(err) => Outcome::Failed(err.to_string()),
                });
            self.audit.record(&entry)?;
        }

        outcome
    }

    /// The storage call for one action.
    async fn run(
        &self,
        ctx: &Ctx,
        action: Action,
        resource: &ResourceMeta,
        args: &Map<String, Value>,
    ) -> Result<Value> {
        match action {
            Action::List => self.backend.list(ctx, resource).await,
            Action::Read => {
                let id = require_string(args, "id")?;
                self.backend.get(ctx, resource, &id).await
            }
            Action::Create => self.backend.create(ctx, resource, args).await,
            Action::Update => {
                let id = require_string(args, "id")?;
                self.backend.update(ctx, resource, &id, args).await
            }
            Action::Delete => {
                let id = require_string(args, "id")?;
                self.backend.delete(ctx, resource, &id).await
            }
        }
    }

    fn entry(
        &self,
        ctx: &Ctx,
        meta: &CommandMeta,
        decision: &striga_policy::Decision,
        args: &Map<String, Value>,
    ) -> AuditEntry {
        AuditEntry::new(
            ctx.actor(),
            meta,
            decision.verdict.as_str(),
            decision.layer.as_str(),
            Value::Object(args.clone()),
        )
        .with_rule(decision.rule.clone(), decision.reason.clone())
        .with_tenant(ctx.tenant.clone())
        .with_role(ctx.role.clone())
    }

    /// Answers an outstanding `Ask` by persisting the rule.
    ///
    /// This is D5's "always allow": the answer becomes a line in
    /// `policies/project.toml`, so the next run does not ask again and the
    /// file's history shows who widened what.
    pub fn always_allow(&mut self, ctx: &Ctx, command: &str) -> Result<String> {
        let meta = self
            .registry
            .command(command)
            .ok_or_else(|| Error::UnknownCommand(command.to_string()))?;
        let action = meta
            .action
            .ok_or_else(|| Error::NotCrud(command.to_string()))?;
        let resource = meta
            .resource
            .ok_or_else(|| Error::NotCrud(command.to_string()))?;

        let rule = self.policy.persist_always_allow(&Request {
            subject: &ctx.subject,
            action,
            resource,
            policy: meta.policy,
            safety: meta.safety,
        })?;
        Ok(rule.as_line())
    }
}

/// Command arguments as an object, whatever the transport sent.
///
/// `null` is an empty call (`list_notes()` from the generated client sends
/// `{}`, the CLI may send nothing), and a bare scalar is wrapped rather than
/// rejected so a one-argument command stays callable from a shell.
fn normalise_args(args: Value) -> Map<String, Value> {
    match args {
        Value::Object(map) => map,
        Value::Null => Map::new(),
        other => {
            let mut map = Map::new();
            map.insert("value".into(), other);
            map
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_log::FileLog;
    use crate::testing;
    use striga_obs::MemorySink;
    use striga_policy::{Layer, Rule};

    /// A harness that keeps a typed handle on the sink.
    ///
    /// The `App` holds the sink behind `dyn AuditSink`, so the test shares one
    /// through an `Arc` — `striga_obs` implements the trait for `Arc<T>`
    /// exactly so this needs no wrapper type.
    struct Harness {
        app: App,
        sink: std::sync::Arc<MemorySink>,
        dir: std::path::PathBuf,
    }

    impl Harness {
        fn new(tag: &str, policy: Policy) -> Self {
            let dir = testing::tempdir(tag);
            let backend = FileLog::open(dir.join("log.json"), "file-log").unwrap();
            let sink = std::sync::Arc::new(MemorySink::new());
            let app = App::new(
                &testing::REGISTRY,
                Box::new(backend),
                policy,
                Box::new(sink.clone()),
            );
            Self { app, sink, dir }
        }

        fn entries(&self) -> Vec<AuditEntry> {
            self.sink.entries()
        }
    }

    impl Drop for Harness {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// A policy that allows deletes too, as a project file would.
    fn permissive() -> Policy {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![Rule::new("*", "*", "*", Verdict::Allow).because("test fixture")],
            )
            .unwrap();
        policy
    }

    /// The Phase 1 exit criterion: create, update and delete each leave an
    /// audit entry that records the policy verdict.
    #[test]
    fn every_mutation_leaves_an_audit_entry_with_the_verdict() {
        let h = Harness::new("audit-crud", permissive());
        let ctx = Ctx::local();

        testing::block_on(async {
            let created = h
                .app
                .dispatch(
                    &ctx,
                    "create_note",
                    serde_json::json!({ "title": "hello", "done": false }),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            h.app
                .dispatch(
                    &ctx,
                    "update_note",
                    serde_json::json!({ "id": id, "title": "changed" }),
                )
                .await
                .unwrap();

            h.app
                .dispatch(&ctx, "delete_note", serde_json::json!({ "id": id }))
                .await
                .unwrap();
        });

        let entries = h.entries();
        let commands: Vec<&str> = entries.iter().map(|e| e.command.as_str()).collect();
        assert_eq!(
            commands,
            vec!["create_note", "update_note", "delete_note"],
            "one entry per mutation, in order"
        );

        for entry in &entries {
            assert_eq!(entry.verdict, "allow", "{entry}");
            assert_eq!(entry.layer, "project", "the deciding layer is recorded");
            assert!(entry.rule.is_some(), "the deciding rule is recorded");
            assert_eq!(entry.outcome, Outcome::Ok);
            assert_eq!(entry.actor, "human:local");
        }
    }

    #[test]
    fn a_read_passes_the_gate_but_does_not_fill_the_audit_log() {
        let h = Harness::new("audit-read", permissive());
        let ctx = Ctx::local();

        testing::block_on(async {
            h.app
                .dispatch(
                    &ctx,
                    "create_note",
                    serde_json::json!({ "title": "x", "done": false }),
                )
                .await
                .unwrap();
            h.app
                .dispatch(&ctx, "list_notes", Value::Null)
                .await
                .unwrap();
        });

        let entries = h.entries();
        assert_eq!(entries.len(), 1, "only the mutation is recorded");
        assert_eq!(entries[0].command, "create_note");
    }

    /// A denied read really is denied — gating reads is not decoration.
    #[test]
    fn a_denied_read_does_not_reach_the_backend() {
        let mut policy = permissive();
        // The agent layer outranks the project layer
        // (docs/04-collaboration.md §3.5), so the preset's own rule wins over
        // the project's blanket allow — the agent is denied, the human is not.
        policy
            .set_layer(
                Layer::Agent,
                vec![Rule::new("agent:*", "*", "Note", Verdict::Deny).because("not for agents")],
            )
            .unwrap();
        let h = Harness::new("deny-read", policy);

        testing::block_on(async {
            let err = h
                .app
                .dispatch(&Ctx::agent("claude"), "list_notes", Value::Null)
                .await
                .unwrap_err();
            assert!(err.is_refusal());
            assert!(matches!(err, Error::Denied { .. }));
            assert!(err.to_string().contains("not for agents"), "{err}");

            h.app
                .dispatch(&Ctx::local(), "list_notes", Value::Null)
                .await
                .unwrap();
        });
    }

    #[test]
    fn a_refused_mutation_is_recorded_and_never_runs() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![
                    Rule::new("agent:*", "delete", "*", Verdict::Deny)
                        .because("an agent does not delete data without review"),
                ],
            )
            .unwrap();
        let h = Harness::new("deny-delete", policy);

        testing::block_on(async {
            let created = h
                .app
                .dispatch(
                    &Ctx::local(),
                    "create_note",
                    serde_json::json!({ "title": "x", "done": false }),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            let err = h
                .app
                .dispatch(
                    &Ctx::agent("claude"),
                    "delete_note",
                    serde_json::json!({ "id": id }),
                )
                .await
                .unwrap_err();
            assert!(matches!(err, Error::Denied { .. }));

            // The record is still there: the gate ran before the backend.
            let listed = h
                .app
                .dispatch(&Ctx::local(), "list_notes", Value::Null)
                .await
                .unwrap();
            assert_eq!(listed.as_array().unwrap().len(), 1);
        });

        let refused = h
            .entries()
            .into_iter()
            .find(|e| e.command == "delete_note")
            .expect("the attempt is in the audit log");
        assert_eq!(refused.verdict, "deny");
        assert_eq!(refused.actor, "agent:claude");
        assert!(matches!(refused.outcome, Outcome::Refused(_)));
    }

    /// `Ask` is neither allowed nor denied — and the default layer asks on a
    /// destructive command (docs/06-cli.md §4).
    #[test]
    fn an_unanswered_ask_is_an_error_not_a_quiet_allow() {
        let h = Harness::new("ask", Policy::new());
        let ctx = Ctx::local();

        testing::block_on(async {
            let created = h
                .app
                .dispatch(
                    &ctx,
                    "create_note",
                    serde_json::json!({ "title": "x", "done": false }),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            let err = h
                .app
                .dispatch(&ctx, "delete_note", serde_json::json!({ "id": id }))
                .await
                .unwrap_err();
            assert!(matches!(err, Error::NeedsAnswer { .. }), "{err}");
            assert!(err.to_string().contains("make:policy"), "{err}");

            // Nothing was deleted.
            let listed = h
                .app
                .dispatch(&ctx, "list_notes", Value::Null)
                .await
                .unwrap();
            assert_eq!(listed.as_array().unwrap().len(), 1);
        });

        let asked = h
            .entries()
            .into_iter()
            .find(|e| e.command == "delete_note")
            .expect("an unanswered ask is still an audit entry");
        assert_eq!(asked.verdict, "ask");
        assert_eq!(asked.layer, "default");
    }

    #[test]
    fn always_allow_persists_the_answer_and_the_next_call_succeeds() {
        let dir = testing::tempdir("always-allow");
        let backend = FileLog::open(dir.join("log.json"), "file-log").unwrap();
        let mut app = App::new(
            &testing::REGISTRY,
            Box::new(backend),
            Policy::load(&dir).unwrap(),
            Box::new(MemorySink::new()),
        );
        let ctx = Ctx::local();

        testing::block_on(async {
            let created = app
                .dispatch(
                    &ctx,
                    "create_note",
                    serde_json::json!({ "title": "x", "done": false }),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            assert!(
                app.dispatch(&ctx, "delete_note", serde_json::json!({ "id": &id }))
                    .await
                    .is_err()
            );

            let rule = app.always_allow(&ctx, "delete_note").unwrap();
            assert!(rule.contains("delete"), "{rule}");
            assert!(rule.contains("allow"), "{rule}");

            app.dispatch(&ctx, "delete_note", serde_json::json!({ "id": id }))
                .await
                .unwrap();
        });

        // The answer outlives the process.
        assert!(dir.join("project.toml").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_sensitive_argument_never_reaches_the_audit_log() {
        let h = Harness::new("redact", permissive());
        testing::block_on(async {
            h.app
                .dispatch(
                    &Ctx::local(),
                    "create_note",
                    serde_json::json!({ "title": "x", "done": false, "secret": "hunter2" }),
                )
                .await
                .unwrap();
        });

        let entry = &h.entries()[0];
        assert_eq!(entry.args["secret"], striga_obs::REDACTED);
        assert!(
            !serde_json::to_string(entry).unwrap().contains("hunter2"),
            "the value must not survive anywhere in the entry"
        );
    }

    #[test]
    fn the_tenant_guard_applies_through_dispatch() {
        let h = Harness::new("dispatch-tenant", permissive());

        testing::block_on(async {
            h.app
                .dispatch(
                    &Ctx::local().in_tenant("ws-1"),
                    "create_scoped_note",
                    serde_json::json!({ "title": "x", "done": false }),
                )
                .await
                .unwrap();

            // Another tenant sees nothing…
            let other = h
                .app
                .dispatch(
                    &Ctx::local().in_tenant("ws-2"),
                    "list_scoped_notes",
                    Value::Null,
                )
                .await
                .unwrap();
            assert_eq!(other.as_array().unwrap().len(), 0);

            // …and no tenant at all is an error, not everything.
            let err = h
                .app
                .dispatch(&Ctx::local(), "list_scoped_notes", Value::Null)
                .await
                .unwrap_err();
            assert!(matches!(err, Error::TenantRequired { .. }), "{err}");
        });
    }

    #[test]
    fn a_failed_mutation_is_recorded_as_failed() {
        let h = Harness::new("failed", permissive());
        testing::block_on(async {
            let err = h
                .app
                .dispatch(
                    &Ctx::local(),
                    "update_note",
                    serde_json::json!({ "id": "no-such", "title": "x" }),
                )
                .await
                .unwrap_err();
            assert!(matches!(err, Error::NotFound { .. }));
        });

        let entry = &h.entries()[0];
        assert!(matches!(entry.outcome, Outcome::Failed(_)), "{entry}");
        assert_eq!(entry.verdict, "allow", "it was allowed, then it failed");
    }

    #[test]
    fn an_unknown_command_is_refused_before_anything_else() {
        let h = Harness::new("unknown", permissive());
        testing::block_on(async {
            let err = h
                .app
                .dispatch(&Ctx::local(), "drop_everything", Value::Null)
                .await
                .unwrap_err();
            assert!(matches!(err, Error::UnknownCommand(_)));
        });
        assert!(h.entries().is_empty());
    }

    /// The builder assembles the same runtime `App::new` does — it is a
    /// second spelling, not a second pipeline.
    #[test]
    fn the_builder_assembles_the_same_runtime_as_the_constructor() {
        let dir = testing::tempdir("builder-ok");
        let app = App::builder(&testing::REGISTRY)
            .backend(Box::new(
                FileLog::open(dir.join("log.json"), "file-log").unwrap(),
            ))
            .policy(permissive())
            .audit(Box::new(MemorySink::new()))
            .build()
            .unwrap();

        assert_eq!(app.backend_id(), "file-log");
        assert_eq!(app.report().len(), 3);
        testing::block_on(async {
            app.dispatch(
                &Ctx::local(),
                "create_note",
                serde_json::json!({ "title": "x", "done": false }),
            )
            .await
            .unwrap();
        });
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Nothing is defaulted: a builder missing the audit sink fails and names
    /// it, rather than producing an `App` that allows mutations and records
    /// none of them.
    #[test]
    fn a_builder_missing_a_part_fails_and_names_the_part() {
        let dir = testing::tempdir("builder-missing");
        let err = App::builder(&testing::REGISTRY)
            .backend(Box::new(
                FileLog::open(dir.join("log.json"), "file-log").unwrap(),
            ))
            .policy(permissive())
            .build()
            .unwrap_err();
        assert!(
            matches!(err, Error::Incomplete { part: "audit sink" }),
            "{err}"
        );
        assert!(err.to_string().contains("audit sink"), "{err}");

        let err = App::builder(&testing::REGISTRY).build().unwrap_err();
        assert!(
            matches!(err, Error::Incomplete { part: "backend" }),
            "{err}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_report_names_the_store_the_policy_and_the_sink() {
        let h = Harness::new("report", permissive());
        let report = h.app.report();
        assert_eq!(report.len(), 3);
        assert!(report[0].contains("file-log"), "{:?}", report);
        assert!(report[1].contains("policy"), "{:?}", report);
        assert!(report[2].contains("audit"), "{:?}", report);
    }

    #[test]
    fn arguments_arrive_whatever_shape_the_transport_used() {
        assert!(normalise_args(Value::Null).is_empty());
        assert_eq!(
            normalise_args(serde_json::json!({ "id": "n1" }))["id"],
            "n1"
        );
        assert_eq!(normalise_args(serde_json::json!("n1"))["value"], "n1");
    }

    /// `--as <role>` narrows: an agent the project allows to delete is still
    /// stopped when the role denies it.
    #[test]
    fn acting_with_a_narrower_role_can_refuse_what_the_subject_may_do() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![
                    Rule::new("agent:*", "delete", "*", Verdict::Allow),
                    Rule::new("role:viewer", "delete", "*", Verdict::Deny)
                        .because("a viewer does not delete"),
                ],
            )
            .unwrap();
        let h = Harness::new("role-narrow", policy);

        testing::block_on(async {
            let created = h
                .app
                .dispatch(
                    &Ctx::agent("claude"),
                    "create_note",
                    serde_json::json!({ "title": "x", "done": false }),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            // Without the role the agent deletes…
            h.app
                .dispatch(
                    &Ctx::agent("claude"),
                    "delete_note",
                    serde_json::json!({ "id": &id }),
                )
                .await
                .unwrap();

            let created = h
                .app
                .dispatch(
                    &Ctx::agent("claude"),
                    "create_note",
                    serde_json::json!({ "title": "y", "done": false }),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            // …with the narrower role the same call is refused.
            let err = h
                .app
                .dispatch(
                    &Ctx::agent("claude").as_role("viewer"),
                    "delete_note",
                    serde_json::json!({ "id": &id }),
                )
                .await
                .unwrap_err();
            assert!(matches!(err, Error::Denied { .. }), "{err}");
            assert!(
                err.to_string().contains("a viewer does not delete"),
                "{err}"
            );
        });
    }

    /// …and it never widens: a denied subject stays denied even when the role
    /// would allow.
    #[test]
    fn acting_with_a_wider_role_does_not_lift_a_denial() {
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
        let h = Harness::new("role-wide", policy);

        testing::block_on(async {
            let created = h
                .app
                .dispatch(
                    &Ctx::local(),
                    "create_note",
                    serde_json::json!({ "title": "x", "done": false }),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            let err = h
                .app
                .dispatch(
                    &Ctx::agent("claude").as_role("admin"),
                    "delete_note",
                    serde_json::json!({ "id": id }),
                )
                .await
                .unwrap_err();
            assert!(matches!(err, Error::Denied { .. }), "{err}");
        });
    }

    /// A refusal through a role is audited like any other refusal: the actor
    /// stays the subject, the role is recorded beside it, and the decision
    /// names the rule that said no.
    #[test]
    fn a_refusal_through_a_role_is_audited_with_the_role_beside_the_actor() {
        let mut policy = Policy::new();
        policy
            .set_layer(
                Layer::Project,
                vec![
                    Rule::new("agent:*", "delete", "*", Verdict::Allow),
                    Rule::new("role:viewer", "delete", "*", Verdict::Deny)
                        .because("a viewer does not delete"),
                ],
            )
            .unwrap();
        let h = Harness::new("role-audit", policy);

        testing::block_on(async {
            let created = h
                .app
                .dispatch(
                    &Ctx::agent("claude"),
                    "create_note",
                    serde_json::json!({ "title": "x", "done": false }),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            h.app
                .dispatch(
                    &Ctx::agent("claude").as_role("viewer"),
                    "delete_note",
                    serde_json::json!({ "id": id }),
                )
                .await
                .unwrap_err();
        });

        let refused = h
            .entries()
            .into_iter()
            .find(|e| e.command == "delete_note")
            .expect("the attempt is in the audit log");
        assert_eq!(refused.actor, "agent:claude");
        assert_eq!(refused.role.as_deref(), Some("viewer"));
        assert_eq!(refused.verdict, "deny");
        assert!(matches!(refused.outcome, Outcome::Refused(_)));
        assert!(
            refused
                .rule
                .as_deref()
                .unwrap_or("")
                .contains("role:viewer"),
            "the entry names the rule that refused: {refused}"
        );
    }
}
