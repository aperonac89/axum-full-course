mod config;
mod handlers;

use crate::config::{AppState, production_state};
use crate::handlers::{
    SharedLeftRight, admin_routes, config_only, count_hit, create_todo, delete_todo,
    extension_value, greet_in_language, greet_with, increment_counter, list_todos, now_from_clock,
    read_counter, read_journal, read_todo, reset_counter, whoami, write_journal,
};
use axum::{
    Router,
    extract::Extension,
    response::Json,
    routing::{get, post},
};

#[tokio::main]
async fn main() {
    let port = std::env::var("AXUM_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(3007);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap_or_else(|error| {
            panic!("not possible to bind to port [{}], error: {}", port, error)
        });
    println!("Module 07 (Shared state) listening on http://127.0.0.1:{port}");
    axum::serve(listener, build_app(production_state()))
        .await
        .expect("server stopped unexpectedly");
}

fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/", get(dashboard))
        .route("/counter", get(read_counter).post(increment_counter))
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/{id}", get(read_todo).delete(delete_todo))
        .route("/config", get(config_only))
        .route("/greet/{name}", get(greet_with))
        .route("/extension", get(extension_value))
        .route("/hits", get(count_hit))
        .route("/now", get(now_from_clock))
        .route("/journal", get(read_journal).post(write_journal))
        .route("/greet/{lang}/{name}", get(greet_in_language))
        .route("/whoami", get(whoami))
        .merge(admin_routes())
        .route("/counter/reset", post(reset_counter))
        .layer(Extension(SharedLeftRight {
            who: "the lesson-6 layer".into(),
        }))
        .with_state(state)
}

async fn dashboard() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "module": "07 Shared state",
        "lessons": [
            "GET|POST /counter      State + std Mutex",
            "GET|POST /todos        State + tokio RwLock",
            "GET|DELETE /todos/{id} same state, typed routes",
            "GET /config            State<Config> via FromRef",
            "GET /greet/{name}      Arc<dyn Greeter>",
            "GET /extension         Extension<> alternative",
            "GET /hits              AtomicU64 (lock-free)",
            "GET /now               Arc<dyn Clock> injected",
            "GET|POST /journal      tokio Mutex held across .await",
            "GET /greet/{lang}/{name} registry of Arc<dyn Greeter> (en|hi|es)",
            "GET /whoami            CUSTOM extractor CurrentUser (x-user: asha)",
            "GET /admin/summary     sub-router typed Router<AppState>"
        ]
    }))
}
