//! Testowy bin na PC (etapy 1–4): ten sam `router()` co pójdzie do .so na TV.
//! Angular łączy się tu zanim jest emulator. Baza: `tvlatch-test.db` w katalogu roboczym.
//! Statyki: `TVLATCH_WEB_DIR` albo domyślnie `web/dist` (względem katalogu roboczego).

use std::path::PathBuf;

use tvlatch_agent::{db, router, AppState};

const DB_PATH: &str = "tvlatch-test.db";

#[tokio::main]
async fn main() {
    db::init_db(DB_PATH).expect("nie udało się otworzyć bazy SQLite");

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
