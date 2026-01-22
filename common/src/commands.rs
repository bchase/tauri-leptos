#[cfg(not(target_family = "wasm"))]
use tauri::State;
use crate::types::{Person};

#[cfg(not(target_family = "wasm"))]
use sqlx::{Pool, Sqlite};

#[cfg(not(target_family = "wasm"))]
pub struct Config {
    pub db: Pool<Sqlite>,
}

#[cfg(not(target_family = "wasm"))]
#[tauri_interop::command]
pub async fn list_people(cfg: State<'_, Config>) -> Result<Vec<Person>, String>{
    let rows = sqlx::query_as!(Person,
        r#"SELECT * FROM people;"#
    )
        .fetch_all(&cfg.db)
        .await
        .map_err(|e| e.to_string())?;

    Ok(rows)
}

#[tauri_interop::command]
pub async fn greet(name: &str) -> Result<String, String> {
    Ok(format!("Hello, {}! You've been greeted from Rust! (`tauri_interop::command` `Result`)", name))
}

tauri_interop::collect_commands!();
