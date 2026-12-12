//! Solo shell.
//!
//! One IPC command dispatches every contract command through
//! `striga_core::App`, which is where the policy gate and the audit entry
//! live. There is deliberately no second entry point: adding a resource adds
//! no Rust here (docs/03-architecture.md §4).
//!
//! Which store opens is decided by `striga.toml` and emitted into
//! `src/generated/data.rs`, so this file does not know — and cannot open
//! anything the manifest did not ask for.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::Value;
use striga_core::App;
use striga_transport::{IPC_COMMAND, Invoke};
use tauri::State;

#[allow(dead_code)]
#[path = "../../../src/resources/mod.rs"]
mod resources;

#[path = "../../../src/generated/mod.rs"]
mod generated;

/// mDNS discovery of TVs announcing `_tvlatch._tcp.local.` (port 4317).
/// The equivalent of `adb` finding a TV via `_adb-tls-connect._tcp`.
mod discovery;

/// The one command `@striga/client` calls.
///
/// `async` because the pipeline is: `sqlx` is async-native, and a blocking
/// bridge would have to park a database call on the UI thread.
#[tauri::command(rename_all = "snake_case")]
async fn striga_invoke(
    state: State<'_, App>,
    command: String,
    args: Value,
) -> Result<Value, String> {
    // The name lives in `striga-transport` so this file and `@striga/client`
    // cannot drift apart on it.
    let _ = IPC_COMMAND;

    striga_transport::dispatch(
        state.inner(),
        &generated::local_ctx(),
        Invoke { command, args },
    )
    .await
    .map_err(|err| err.to_string())
}

fn main() {
    // Logs to stderr: stdout is the protocol (docs/03-architecture.md §5).
    striga_obs::init();
    enter_project_root();

    let app = tauri::async_runtime::block_on(generated::open_app(&generated::REGISTRY))
        .expect("the runtime could not be opened");

    // Every optional backend reports the path it actually took — the store,
    // the policy layers in force, and where the audit log goes.
    for line in app.report() {
        eprintln!("{line}");
    }

    // The L0 half of the TypeScript story: `Invoke` carries `specta::Type`,
    // so the envelope's shape is exported from the derive, not hand-written.
    // Per-command TypeScript stays the generated client — `tauri-specta`
    // types one Tauri command each, and Striga has exactly one
    // (`striga_invoke` carries every contract command in its arguments).
    fn _specta<T: specta::Type>() {}
    _specta::<Invoke>();

    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            striga_invoke,
            discovery::discover_tvs_cmd
        ])
        .run(tauri::generate_context!())
        .expect("tauri");
}

/// Moves into the project root (the directory holding `striga.toml`).
///
/// The generated runtime reads `policies/` and writes `.striga/` relative
/// to the working directory, but `tauri dev` starts this binary from
/// `ui/src-tauri/`. Without this the policy layers silently fail to load
/// and every destructive command is refused as "ask". An installed build
/// that finds no `striga.toml` above it stays where it was started.
fn enter_project_root() {
    let Ok(start) = std::env::current_dir() else {
        return;
    };
    if let Some(root) = start
        .ancestors()
        .find(|dir| dir.join("striga.toml").is_file())
    {
        let _ = std::env::set_current_dir(root);
    }
}
