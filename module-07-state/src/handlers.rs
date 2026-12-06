use crate::config::{AppState, Clock, Config, DbState, UserDirectory};
use axum::{
    Router,
    extract::{Extension, FromRef, FromRequestParts, Path, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
    routing::get,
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

pub async fn list_todos(State(state): State<DbState>) -> Json<Vec<TodoOut>> {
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
    State(state): State<DbState>,
    State(config): State<Config>,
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
    if next_id > config.max_todos {
        return (
            StatusCode::INSUFFICIENT_STORAGE,
            Json(TodoOut {
                id: next_id,
                title: format!("The todos limit is {}", config.max_todos),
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
    State(state): State<DbState>,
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
    State(state): State<DbState>,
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
    pub who: String,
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

pub struct CurrentUser {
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

pub async fn whoami(user: CurrentUser) -> String {
    let article = if user.role.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{} is {} {}\n", user.name, article, user.role)
}

// porque este router lleva AppState?
pub fn admin_routes() -> Router<AppState> {
    Router::new().route("/admin/summary", get(admin_summary))
}

pub async fn admin_summary(State(state): State<AppState>, user: CurrentUser) -> Response {
    if user.role != "admin" {
        return (StatusCode::FORBIDDEN, "admins only\n").into_response();
    }

    let todos = state.todos.todos.read().await.len();
    let hits = state.hits.load(Ordering::Relaxed);
    Json(serde_json::json!({
        "todos": todos,
        "hits": hits,
        "app": state.config.app_name
    }))
    .into_response()
}

// Exercise 1
pub async fn reset_counter(State(state): State<AppState>) -> Response {
    let mut counter = state.counter.lock().expect("counter lock recovered");
    *counter = 0;
    Json(serde_json::json!({
        "note": "counter has been restored"
    }))
    .into_response()
}
// End of exercise 1

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{build_app, config::production_state};
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    struct FrozenClock;
    impl Clock for FrozenClock {
        fn now_epoch(&self) -> u64 {
            1_700_000_000
        }
    }

    async fn body_text(response: Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn frozen_clock_is_visible_to_handlers() {
        let mut state = production_state();
        state.clock = Arc::new(FrozenClock);
        let response = build_app(state)
            .oneshot(Request::get("/now").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(body_text(response).await, r#"{"timestamp":1700000000}"#);
    }

    #[tokio::test]
    async fn counter_increments() {
        let app = build_app(production_state());
        let first = app
            .clone()
            .oneshot(Request::post("/counter").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(body_text(first).await, "1");
        let second = app
            .oneshot(Request::post("/counter").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(body_text(second).await, "2");
    }

    #[tokio::test]
    async fn current_user_extractor_checks_header_and_role() {
        let app = build_app(production_state());
        let anonymous = app
            .clone()
            .oneshot(Request::get("/whoami").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);

        let reader = app
            .clone()
            .oneshot(
                Request::get("/admin/summary")
                    .header("x-user", "ravi")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(reader.status(), StatusCode::FORBIDDEN);
        let admin = app
            .oneshot(
                Request::get("/admin/summary")
                    .header("x-user", "asha")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(admin.status(), StatusCode::OK);
    }
}
