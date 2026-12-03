use axum::{
    body::{Body, Bytes},
    http::header,
    response::{IntoResponse, Response},
};
use futures_util::stream;
use std::convert::Infallible;
use tokio::time::Duration;

pub async fn stream_demo() -> Response {
    let chunks = stream::unfold(1u32, |step| async move {
        if step > 5 {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        let chunk: Result<Bytes, Infallible> = Ok(Bytes::from(format!("chunk {step} of 5\n")));
        Some((chunk, step + 1))
    });
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        Body::from_stream(chunks),
    )
        .into_response()
}
