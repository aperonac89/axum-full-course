use crate::config::{AppState, Clock, Config, UserDirectory};
use axum::{
    extract::{Extension, FromRef, FromRequestParts, Path, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, atomic::Ordering};

// Lesson 2
pub async fn read_counter(State(state): State<AppState>) -> Json<u64> {
    let current = *state.counter.lock().expect("counter lock recovered");
    Json(current)
}

pub async fn increment_counter(State(state): State<AppState>) -> Json<u64> {
    let mut guard = state.counter.lock().expect("counter lock recovered");
    *guard += 1;
    Json(*guard)
}

// Lesson 3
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

pub async fn read_todo(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> (StatusCode, Json<TodoOut>) {
    let todos = state.todos.read().await;
    match todos.get(&id) {
        Some(todo) => (
            StatusCode::OK,
            Json(TodoOut {
                id,
                title: todo.to_string(),
            }),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(TodoOut {
                id,
                title: format!("no todo with id [{id}]"),
            }),
        ),
    }
}

pub async fn delete_todo(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> (StatusCode, Json<TodoOut>) {
    let mut todos = state.todos.write().await;
    match todos.remove(&id) {
        Some(title) => (StatusCode::NO_CONTENT, Json(TodoOut { id, title })),
        None => (
            StatusCode::NOT_FOUND,
            Json(TodoOut {
                id,
                title: format!("no todo with id [{id}]"),
            }),
        ),
    }
}

// Lesson 4
impl FromRef<AppState> for Config {
    fn from_ref(state: &AppState) -> Self {
        state.config.clone()
    }
}

pub async fn config_only(State(config): State<Config>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "app_name": config.app_name,
        "max_todos": config.max_todos,
        "note": "Used fromref to get config state"
    }))
}

// Lesson 5
pub async fn greet_with(State(state): State<AppState>, Path(name): Path<String>) -> String {
    state.greeter.greet(&name)
}

// Lesson 6
#[derive(Clone)]
pub struct SharedLeftRight {
    who: String,
}

pub async fn extension_value(
    Extension(shared): Extension<SharedLeftRight>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "who": shared.who,
        "notes": "Extension delivered this; State would have compile checks, this is a runtime trust",
    }))
}

// Leson 7
pub async fn count_hit(State(state): State<AppState>) -> Json<u64> {
    Json(state.hits.fetch_add(1, Ordering::Relaxed) + 1)
}

impl FromRef<AppState> for Arc<dyn Clock> {
    fn from_ref(state: &AppState) -> Self {
        state.clock.clone()
    }
}

pub async fn now_from_clock(State(clock): State<Arc<dyn Clock>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "timestamp": clock.now_epoch()
    }))
}

pub async fn read_journal(State(state): State<AppState>) -> Json<Vec<String>> {
    Json(state.journal.lock().await.clone())
}

pub async fn write_journal(
    State(state): State<AppState>,
    title: String,
) -> (StatusCode, Json<usize>) {
    let mut journal = state.journal.lock().await;
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    journal.push(title.trim().to_string());
    (StatusCode::CREATED, Json(journal.len()))
}

pub async fn greet_in_language(
    State(state): State<AppState>,
    Path((lang, name)): Path<(String, String)>,
) -> Response {
    match state.greeters.get(lang.as_str()) {
        Some(greeter) => greeter.greet(&name).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            format!("no greeter for lang [{lang}] "),
        )
            .into_response(),
    }
}

// Lesson 8
impl FromRef<AppState> for Arc<UserDirectory> {
    fn from_ref(state: &AppState) -> Self {
        state.users.clone()
    }
}

struct CurrentUser {
    name: String,
    role: &'static str,
}

impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
    Arc<UserDirectory>: FromRef<S>,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let directory = Arc::<UserDirectory>::from_ref(state);
        let name = parts
            .headers
            .get("x-user")
            .and_then(|user| user.to_str().ok())
            .ok_or((
                StatusCode::UNAUTHORIZED,
                "send and x-user header in the request",
            ))?;

        let role = directory
            .roles
            .get(name)
            .copied()
            .ok_or((StatusCode::FORBIDDEN, "unknown users"))?;
        Ok(CurrentUser {
            name: name.to_string(),
            role,
        })
    }
}
