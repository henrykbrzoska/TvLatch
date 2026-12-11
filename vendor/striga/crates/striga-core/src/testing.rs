//! Fixtures shared by the runtime's tests and by `striga-data`'s.
//!
//! Behind the `testing` feature so a backend in another crate can be checked
//! against **the same** registry the file log is checked against. Two sets of
//! fixtures would let two backends disagree about what the contract says while
//! both of their test suites stayed green — and the contract is the one thing
//! they are supposed to agree on.

use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll, Wake, Waker};

use serde_json::{Map, Value};
use striga_contract::command::{Action, Safety};
use striga_contract::field::SyncStrategy;
use striga_contract::meta::{ArgMeta, CommandMeta, FieldMeta, Registry, ResourceMeta};

static FIELDS: &[FieldMeta] = &[
    FieldMeta {
        name: "id",
        ty: "id(Note)",
        optional: false,
        indexed: false,
        sensitive: false,
        is_id: true,
        sync: SyncStrategy::Lww,
        max: None,
    },
    FieldMeta {
        name: "title",
        ty: "string",
        optional: false,
        indexed: true,
        sensitive: false,
        is_id: false,
        sync: SyncStrategy::Lww,
        max: None,
    },
    FieldMeta {
        name: "body",
        ty: "text",
        optional: true,
        indexed: false,
        sensitive: false,
        is_id: false,
        sync: SyncStrategy::Lww,
        max: None,
    },
    FieldMeta {
        name: "done",
        ty: "bool",
        optional: true,
        indexed: false,
        sensitive: false,
        is_id: false,
        sync: SyncStrategy::Lww,
        max: None,
    },
    FieldMeta {
        name: "secret",
        ty: "string",
        optional: true,
        indexed: false,
        sensitive: true,
        is_id: false,
        sync: SyncStrategy::Lww,
        max: None,
    },
];

/// A single-tenant `Note`.
pub static NOTE: ResourceMeta = ResourceMeta {
    name: "Note",
    table: "notes",
    tenant: None,
    fields: FIELDS,
};

/// The same resource, scoped to a workspace — for the tenant guard.
pub static SCOPED_NOTE: ResourceMeta = ResourceMeta {
    name: "ScopedNote",
    table: "scoped_notes",
    tenant: Some("workspace"),
    fields: FIELDS,
};

static ID_ARG: &[ArgMeta] = &[ArgMeta {
    name: "id",
    ty: "id(Note)",
    optional: false,
    sensitive: false,
    max: None,
    min: None,
}];

static CREATE_ARGS: &[ArgMeta] = &[
    ArgMeta {
        name: "title",
        ty: "string",
        optional: false,
        sensitive: false,
        max: None,
        min: None,
    },
    ArgMeta {
        name: "secret",
        ty: "string",
        optional: true,
        sensitive: true,
        max: None,
        min: None,
    },
];

static COMMANDS: &[CommandMeta] = &[
    CommandMeta {
        name: "create_note",
        policy: "note.create",
        resource: Some("Note"),
        action: Some(Action::Create),
        safety: Safety::Mutating,
        audit: true,
        events: &["NoteCreated"],
        args: CREATE_ARGS,
        returns: "Note",
        doc: None,
    },
    CommandMeta {
        name: "get_note",
        policy: "note.read",
        resource: Some("Note"),
        action: Some(Action::Read),
        safety: Safety::ReadOnly,
        audit: false,
        events: &[],
        args: ID_ARG,
        returns: "Note",
        doc: None,
    },
    CommandMeta {
        name: "update_note",
        policy: "note.update",
        resource: Some("Note"),
        action: Some(Action::Update),
        safety: Safety::Mutating,
        audit: true,
        events: &["NoteChanged"],
        args: ID_ARG,
        returns: "Note",
        doc: None,
    },
    CommandMeta {
        name: "delete_note",
        policy: "note.delete",
        resource: Some("Note"),
        action: Some(Action::Delete),
        safety: Safety::Destructive,
        audit: true,
        events: &["NoteDeleted"],
        args: ID_ARG,
        returns: "()",
        doc: None,
    },
    CommandMeta {
        name: "list_notes",
        policy: "note.list",
        resource: Some("Note"),
        action: Some(Action::List),
        safety: Safety::ReadOnly,
        audit: false,
        events: &[],
        args: &[],
        returns: "Note[]",
        doc: None,
    },
    CommandMeta {
        name: "list_scoped_notes",
        policy: "scoped_note.list",
        resource: Some("ScopedNote"),
        action: Some(Action::List),
        safety: Safety::ReadOnly,
        audit: false,
        events: &[],
        args: &[],
        returns: "ScopedNote[]",
        doc: None,
    },
    CommandMeta {
        name: "create_scoped_note",
        policy: "scoped_note.create",
        resource: Some("ScopedNote"),
        action: Some(Action::Create),
        safety: Safety::Mutating,
        audit: true,
        events: &[],
        args: CREATE_ARGS,
        returns: "ScopedNote",
        doc: None,
    },
];

static RESOURCES: &[ResourceMeta] = &[NOTE, SCOPED_NOTE];

/// The registry the runtime tests dispatch against.
pub static REGISTRY: Registry = Registry {
    app: "demo-notes",
    contract_hash: "test",
    resources: RESOURCES,
    commands: COMMANDS,
    events: &[],
};

/// Command arguments from string pairs — the common shape in these tests.
pub fn args(pairs: &[(&str, &str)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), Value::String((*value).to_string())))
        .collect()
}

/// A unique temporary directory per test.
pub fn tempdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "striga-{tag}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temporary directory");
    dir
}

/// Parks the thread until a waker wakes it.
struct ThreadWaker(std::thread::Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

/// Drives a future to completion on the current thread.
///
/// A real executor would be a dependency, and `striga-core` has no business
/// pulling in a runtime: its backends do their own I/O and whoever embeds it
/// — Tauri, axum, `striga` — already has one. Parking rather than spinning, so
/// a future that genuinely waits does not burn a core.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let waker = Waker::from(Arc::new(ThreadWaker(std::thread::current())));
    let mut cx = TaskContext::from_waker(&waker);

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::park(),
        }
    }
}
