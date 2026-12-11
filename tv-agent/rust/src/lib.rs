// tvlatch-agent: ten sam kod API co pójdzie do .so na TV.
// JNI wejdzie w etapie 3 (cargo-ndk + cienki Kotlin); lib eksponuje router
// żeby bin testowy na PC i przyszły kod JNI używały tego samego API.
pub mod api;
pub mod auth;
pub mod db;
pub mod jni_bridge;

pub use api::{router, AppState};
