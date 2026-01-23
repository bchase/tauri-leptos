use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use common::commands::{Config};

pub async fn connect_sqlite3() -> Result<SqlitePool, Box<dyn std::error::Error>> {
    let db_url = "sqlite:../../tauri-leptos.sqlite3";

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(db_url)
        .await?;

    Ok(pool)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[tokio::main]
pub async fn run() {
    let conn = connect_sqlite3().await.unwrap();

    let cfg = Config {
        db: conn,
    };

    tauri::Builder::default()
        .manage(cfg)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(common::commands::get_handlers())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
