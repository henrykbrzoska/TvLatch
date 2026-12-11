//! The Striga runtime: one path from a command to storage.
//!
//! ```text
//! command → policy gate → handler → repo (tenant guard) → audit
//! ```
//!
//! Everything in this crate serves one invariant: **every mutation goes
//! through a command** (docs/03-architecture.md §4). A command is at once the
//! unit of permissions, audit, the sync event, the MCP tool, undo and the
//! test, and there is no fast path beside it — [`App::dispatch`] owns the
//! [`Backend`], so storage cannot be reached without passing the gate and
//! leaving a trace.
//!
//! Storage itself is **project configuration**, not a property of the
//! framework (docs/12-data.md). This crate ships [`FileLog`] because `none`
//! and `file-log` are real answers for real applications; `striga-data` adds
//! the relational one. Which is open is reported, never assumed: a manifest
//! that says `sqlite` over a JSON log was Phase 0's honest compromise
//! (docs/14-phase0-runtime.md) and [`Backend::report`] is why it was honest.
//!
//! ```no_run
//! use striga_core::{App, Ctx, FileLog};
//! use striga_obs::JsonlSink;
//! use striga_policy::Policy;
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # static REGISTRY: striga_contract::Registry = striga_contract::Registry {
//! #     app: "demo", contract_hash: "x", resources: &[], commands: &[], events: &[] };
//! let app = App::new(
//!     &REGISTRY,
//!     Box::new(FileLog::open(".striga/log.json", "file-log")?),
//!     Policy::load("policies")?,
//!     Box::new(JsonlSink::new(".striga/audit.jsonl")),
//! );
//! for line in app.report() {
//!     eprintln!("{line}");
//! }
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

pub mod app;
pub mod backend;
pub mod ctx;
pub mod error;
pub mod file_log;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use app::{App, AppBuilder};
pub use backend::{Backend, BoxFuture, tenant_column, tenant_of};
pub use ctx::Ctx;
pub use error::{Error, Result};
pub use file_log::{BACKEND_ID, FileLog};

// Re-exported so a backend in another crate, or an application shell, does not
// have to name the versions of these crates itself.
pub use striga_obs as obs;
pub use striga_policy as policy;
