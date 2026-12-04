use crate::config::AppState;
use axum::{extract::State, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};

// Lesson 1
pub async fn read_counter(State(state): State<AppState>) -> Json<u64> {
    let current = *state.counter.lock().expect("counter lock recovered");
    Json(current)
}

pub async fn increment_counter(State(state): State<AppState>) -> Json<u64> {
    let mut guard = state.counter.lock().expect("counter lock recovered");
    *guard += 1;
    Json(*guard)
}

// Lesson 2
#[derive(Deserialize)]
pub struct TodoIn {
    title: String,
}

#[derive(Serialize)]
pub struct TodoOut {
    id: u32,
    title: String,
}

pub async fn list_todos(State(state): State<AppState>) -> Json<Vec<TodoOut>> {
    let todos = state.todos.read().await;
    let mut list: Vec<TodoOut> = todos
        .iter()
        .map(|(id, title)| TodoOut {
            id: *id,
            title: title.clone(),
        })
        .collect();
    list.sort_by_key(|todo| todo.id);
    Json(list)
}

pub async fn create_todo(
    State(state): State<AppState>,
    Json(todo): Json<TodoIn>,
) -> (StatusCode, Json<TodoOut>) {
    if todo.title.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(TodoOut {
                id: 0,
                title: "title required".to_string(),
            }),
        );
    }

    let mut todos = state.todos.write().await;

    // Preguntar porque se usa copied??
    let next_id = todos.keys().max().copied().unwrap_or(0) + 1;
    if next_id > state.config.max_todos {
        return (
            StatusCode::INSUFFICIENT_STORAGE,
            Json(TodoOut {
                id: next_id,
                title: format!("The todos limit is {}", state.config.max_todos),
            }),
        );
    }

    todos.insert(next_id, todo.title.clone());
    (
        StatusCode::CREATED,
        Json(TodoOut {
            id: next_id,
            title: todo.title,
        }),
    )
}
