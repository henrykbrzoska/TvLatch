//! Replaceable transport (docs/02-decisions.md D2).
//!
//! `local` calls the runtime in-process. `ipc` is the same dispatch reached
//! through one Tauri command, [`IPC_COMMAND`]. HTTP is Phase 3.
//!
//! One envelope rather than one Tauri command per contract command: adding a
//! resource must not add hand-written Rust. The per-command argument types
//! live in the generated TypeScript client, which calls
//! `transport.invoke(commandName, args)` — so the typed surface is on the side
//! that benefits from it, and the bridge stays a single function.
//!
//! What this crate must **not** become is a second way into storage. Every
//! entry point here calls [`striga_core::App::dispatch`], which is where the
//! policy gate and the audit entry live (docs/03-architecture.md §4).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use striga_core::{App, Ctx};

/// Tauri command the solo template registers and `@striga/client` invokes.
pub const IPC_COMMAND: &str = "striga_invoke";

/// Arguments of [`IPC_COMMAND`].
///
/// This is the one type `specta::Type` is still derived on. The derive cannot
/// be used on a contract struct, because `specta-macros` 1.0.5 claims `doc` as
/// a derive helper attribute and every contract struct is doc-commented
/// (docs/16-stack-corrections.md §3); here it works, so the envelope keeps its
/// TypeScript export.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema, specta::Type)]
pub struct Invoke {
    pub command: String,
    pub args: Value,
}

/// In-process transport. Tests and `striga eval` scenarios use this.
#[derive(Debug)]
pub struct Local {
    pub app: App,
}

impl Local {
    pub fn new(app: App) -> Self {
        Self { app }
    }

    pub async fn invoke(
        &self,
        ctx: &Ctx,
        command: &str,
        args: Value,
    ) -> striga_core::Result<Value> {
        self.app.dispatch(ctx, command, args).await
    }
}

/// The same entry the IPC command uses.
///
/// The template calls this and maps the error to a string Tauri can send
/// across the bridge. Kept here rather than in the template so the two cannot
/// drift into two different pipelines.
pub async fn dispatch(app: &App, ctx: &Ctx, invoke: Invoke) -> striga_core::Result<Value> {
    app.dispatch(ctx, &invoke.command, invoke.args).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_envelope_round_trips() {
        let invoke = Invoke {
            command: "create_note".into(),
            args: serde_json::json!({ "title": "x" }),
        };
        let json = serde_json::to_string(&invoke).unwrap();
        let back: Invoke = serde_json::from_str(&json).unwrap();
        assert_eq!(back.command, "create_note");
        assert_eq!(back.args["title"], "x");
    }

    /// The name is shared with `@striga/client`, which hard-codes the same
    /// string. A rename on one side has to fail on the other.
    #[test]
    fn the_ipc_command_name_is_the_one_the_client_calls() {
        assert_eq!(IPC_COMMAND, "striga_invoke");
    }
}
