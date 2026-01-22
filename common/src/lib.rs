// pub mod commands;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Person {
    pub id: i64,
    pub name: String,
}

#[tauri_interop::command]
async fn list_people() -> Vec<Person> {
    todo!()
}

tauri_interop::collect_commands!();

