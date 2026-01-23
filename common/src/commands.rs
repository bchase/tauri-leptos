#[cfg(not(target_family = "wasm"))]
use tauri_interop::command::{TauriState};
use crate::types::{Person};

#[cfg(not(target_family = "wasm"))]
use sqlx::{Pool, Sqlite};

#[cfg(not(target_family = "wasm"))]
pub struct Config {
    pub db: Pool<Sqlite>,
}

// #[tauri_interop::command]
// pub async fn list_people() -> Result<Vec<Person>, String>{
//     Ok(vec![Person {id: 1, name: "person".to_string()}])
// }

#[tauri_interop::command]
pub async fn list_people(state: TauriState<'_, Config>) -> Result<Vec<Person>, String>{
    let rows = sqlx::query_as!(Person,
        r#"SELECT * FROM people;"#
    )
        .fetch_all(&state.db)
        .await
        .map_err(|e| e.to_string())?;

    Ok(rows)
}

#[tauri_interop::command]
pub async fn insert_person(name: String, state: TauriState<'_, Config>) -> Result<Person, String>{
    let row = sqlx::query_as!(Person,
        r#"INSERT INTO people ( name ) VALUES ( $1 ) RETURNING *;"#, name
    )
        .fetch_one(&state.db)
        .await
        .map_err(|e| e.to_string())?;

    Ok(row)
}

#[tauri_interop::command]
pub async fn delete_person(id: i64, state: TauriState<'_, Config>) -> Result<Person, String>{
    let row = sqlx::query_as!(Person,
        r#"DELETE FROM people WHERE id = $1 RETURNING *;"#, id
    )
        .fetch_one(&state.db)
        .await
        .map_err(|e| e.to_string())?;

    Ok(row)
}

#[tauri_interop::command]
pub async fn greet(name: &str) -> Result<String, String> {
    Ok(format!("Hello, {}! You've been greeted from Rust! (`tauri_interop::command` `Result`)", name))
}

tauri_interop::collect_commands!();
