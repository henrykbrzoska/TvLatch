//! PC test binary: the same `router()` that ships in the TV .so.
//! Clients can connect here without a TV/emulator. Database: `tvlatch-test.db` in the working dir.
//! Static files: `TVLATCH_WEB_DIR` or `web/dist` by default (relative to the working dir).

use std::path::PathBuf;

use tvlatch_agent::{db, router, AppState};

const DB_PATH: &str = "tvlatch-test.db";

#[tokio::main]
async fn main() {
    db::init_db(DB_PATH).expect("failed to open the SQLite database");

    let web_dir = std::env::var("TVLATCH_WEB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("web/dist"));
    let state = AppState {
        db_path: DB_PATH.to_string(),
        web_dir: Some(web_dir.clone()),
    };
    let addr = "127.0.0.1:4317";
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!(
        "tvlatch-agent-test listening on http://{addr} (db: {DB_PATH}, web: {})",
        web_dir.display()
    );
    let app = router(state);
    axum::serve(listener, app).await.unwrap();
}
