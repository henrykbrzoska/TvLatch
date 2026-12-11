//! Runtime errors.

use std::path::PathBuf;

/// Every way a dispatched command can fail.
///
/// `Denied` and `NeedsAnswer` are separate variants rather than one "not
/// allowed": the caller has to be able to tell "you may not" from "nobody has
/// said yet", because the second one has a remedy (answer it, or persist the
/// rule) and the first one does not.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unknown command `{0}`")]
    UnknownCommand(String),
    #[error("command `{0}` has no resource action — CRUD dispatch handles only derived commands")]
    NotCrud(String),
    #[error("command `{command}` names resource `{resource}`, which is not in the registry")]
    UnknownResource { command: String, resource: String },
    #[error("missing argument `{0}`")]
    MissingArg(String),
    #[error("record `{id}` was not found in `{resource}`")]
    NotFound { resource: String, id: String },

    /// The gate refused. The command did not run.
    #[error("`{command}` is not allowed: {decision}")]
    Denied { command: String, decision: String },

    /// The gate wants a human answer and nothing has answered.
    ///
    /// Not degraded to `Allow` or to `Deny`: who answers is still open
    /// (docs/10-open-questions.md §1.6), and a gate that picks one of the two
    /// silently makes the whole model untrustworthy.
    #[error(
        "`{command}` needs an answer: {decision}. Record the decision as a rule in `policies/project.toml` (`striga make:policy`) or run with an interactive answerer."
    )]
    NeedsAnswer { command: String, decision: String },

    /// The resource is multi-tenant and the context has no tenant.
    #[error(
        "resource `{resource}` is scoped to `{tenant}`, but the call has no tenant — a missing tenant is not a query over every tenant (docs/02-decisions.md D3)"
    )]
    TenantRequired { resource: String, tenant: String },

    #[error("the audit entry could not be written, so the mutation was refused: {0}")]
    Audit(#[from] striga_obs::Error),

    #[error("policy: {0}")]
    Policy(#[from] striga_policy::Error),

    #[error("failed to read the file log at {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("the file log at {path} is not valid JSON: {source}")]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("failed to write the file log at {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },

    /// [`App::builder`](crate::App::builder) was asked for an `App` before
    /// every part was given.
    ///
    /// Nothing is defaulted. The part most tempting to default is the audit
    /// sink, and an `App` without one allows mutations and records none of
    /// them — which is worse than one that does not start
    /// (docs/03-architecture.md §5).
    #[error(
        "the runtime is incomplete: no {part}. `App::builder` needs a backend, a policy and an audit sink given explicitly — defaulting any of them would be a silent fallback, and defaulting the audit sink would drop the trail of every mutation"
    )]
    Incomplete { part: &'static str },

    /// Anything a backend outside this crate reports.
    ///
    /// A string rather than a type parameter: `striga-data` depends on this
    /// crate, so its error cannot appear here without a cycle, and a boxed
    /// trait object would lose the message that matters at the IPC boundary.
    #[error("{backend}: {message}")]
    Backend { backend: String, message: String },
}

impl Error {
    /// A backend error, for implementations outside this crate.
    pub fn backend(backend: impl Into<String>, message: impl std::fmt::Display) -> Self {
        Self::Backend {
            backend: backend.into(),
            message: message.to_string(),
        }
    }

    /// Whether the gate stopped the command before it ran.
    ///
    /// The transport layer maps this onto a different status than a failure:
    /// "you may not" is not "it broke".
    pub fn is_refusal(&self) -> bool {
        matches!(self, Self::Denied { .. } | Self::NeedsAnswer { .. })
    }
}

pub type Result<T> = std::result::Result<T, Error>;
