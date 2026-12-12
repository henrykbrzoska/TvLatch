// tvlatch-agent: the same API code that ships in the TV .so.
// The lib exposes the router so the PC test binary and the JNI bridge
// share exactly the same API.
pub mod api;
pub mod auth;
pub mod db;
pub mod jni_bridge;

pub use api::{router, AppState};
