mod exercices;
mod lesson1;
mod lesson10;
mod lesson2;
mod lesson3;
mod lesson4;
mod lesson5;
mod lesson6;
mod lesson7;
mod lesson8;
mod lesson9;

use crate::{
    exercices::moved,
    lesson1::hand_built,
    lesson2::custom_type,
    lesson3::stamped_headers,
    lesson4::etched_cookies,
    lesson5::negotiate,
    lesson6::download,
    lesson7::{create_with_location, response_kit},
    lesson8::{csv_report, envelop_demo},
    lesson9::{cache_demo, fallible_part},
    lesson10::stream_demo,
};
use axum::{Router, response::Json, routing::get};

#[tokio::main]
async fn main() {
    let port = std::env::var("AXUM_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(3006);

    let app = Router::new()
        .route("/", get(dashboard))
        .route("/built", get(hand_built))
        .route("/version/{name}", get(custom_type))
        .route("/stamped", get(stamped_headers))
        .route("/cookies", get(etched_cookies))
        .route("/negotiate", get(negotiate))
        .route("/download/{filename}", get(download))
        .route("/response-kit", get(response_kit))
        .route("/envelope", get(envelop_demo))
        .route("/item/{id}", get(create_with_location))
        .route("/report/csv", get(csv_report))
        .route("/cache/{mode}", get(cache_demo))
        .route("/fallible/{value}", get(fallible_part))
        .route("/stream", get(stream_demo))
        .route("/ex1", get(moved));

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap_or_else(|error| panic!("problem to bind to port [{}]: {}", port, error));

    println!("Server running on http://localhost:{}/", port);
    axum::serve(listener, app)
        .await
        .expect("server stopped unexpectedly");
}

async fn dashboard() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "module": "06 Responses in depth",
        "lessons": [
            "GET /built             Response::builder, status 202, custom header",
            "GET /version/{name}    custom IntoResponse type",
            "GET /stamped           header tuples + AppendHeaders + custom part",
            "GET /cookies           hand-forged Set-Cookie",
            "GET /negotiate         Accept: negotiation JSON/HTML/text",
            "GET /download/notes.md attachment headers",
            "GET /response-kit      every built-in response type, explained",
            "GET /items/{id}        201 Created + Location (custom Created<T>)",
            "GET /envelope          custom ApiEnvelope<T> response type",
            "GET /report.csv        custom Csv response type",
            "GET /cache/{mode}      custom IntoResponseParts: CacheControl (no-store|public|private)",
            "GET /fallible-part/{v} custom FALLIBLE IntoResponseParts",
            "GET /stream            streaming body, one chunk every 300 ms"
        ]
    }))
}
