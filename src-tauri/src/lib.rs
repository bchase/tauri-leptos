use tauri::State;
use std::fmt::Error;
use serde::Serialize;
use sqlx::{sqlite::SqlitePoolOptions, Connection, Pool, Sqlite, SqliteConnection, SqlitePool};
// use common::{Person};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// #[tauri::command]
// async fn list_people(cfg: State<'_, Config>) -> Result<Vec<Person>, String>{
//     let rows = sqlx::query_as!(Person,
//         r#"SELECT * FROM people;"#
//     )
//         .fetch_all(&cfg.db)
//         .await
//         .map_err(|e| e.to_string())?;

//     Ok(rows)
// }

pub async fn connect_sqlite3() -> Result<SqlitePool, Box<dyn std::error::Error>> {
    let db_url = "sqlite:../tauri-leptos.sqlite3";

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(db_url)
        .await?;

    Ok(pool)
}

struct Config {
    db: Pool<Sqlite>,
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
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
