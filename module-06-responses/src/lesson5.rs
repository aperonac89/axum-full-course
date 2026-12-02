use axum::{
    http::{HeaderMap, header},
    response::{Html, IntoResponse, Json, Response},
};

pub async fn negotiate(headers: HeaderMap) -> Response {
    let accept = headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    let data = serde_json::json!({"course": "axum full course", "module": 6});

    if accept.contains("application/json") {
        Json(data).into_response()
    } else if accept.contains("text/html") {
        Html("<h1>Axum Full Course</h1><h2>Module 6</h2>").into_response()
    } else {
        format!("negotiation says: plain/text (Accept was '{accept}')\n").into_response()
    }
}
