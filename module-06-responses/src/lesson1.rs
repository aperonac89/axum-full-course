use axum::{
    body::Body,
    http::{StatusCode, header},
    response::Response,
};

pub async fn hand_built() -> Response {
    Response::builder()
        .status(StatusCode::ACCEPTED)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header("x-built-by", "response::builder in axum handler")
        .body(Body::from(
            "This is a response never uses any helper, raw builder, raw body\n",
        ))
        .expect("valid status and handler cannot fail before server runs")
}
