// Exercices
use axum::{
    body::Body,
    http::{StatusCode, header},
    response::Response,
};

// EXERCISE 1
pub async fn moved() -> Response {
    Response::builder()
        .status(StatusCode::PERMANENT_REDIRECT)
        .header(header::LOCATION, "/")
        .body(Body::empty())
        .expect("valid status and handler cannot fail before server runs")
}
