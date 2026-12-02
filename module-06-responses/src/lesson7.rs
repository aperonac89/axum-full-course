use axum::{extract::Path, http::StatusCode, response::Json};
use serde::Serialize;

use crate::lesson2::ApiPayload;
use crate::lesson8::Created;

#[derive(Serialize)]
pub struct KitRow {
    kind: &'static str,
    value: &'static str,
    becomes: &'static str,
}

pub async fn response_kit() -> Json<Vec<KitRow>> {
    let row = |kind, value, becomes| KitRow {
        kind,
        value,
        becomes,
    };

    Json(vec![
        row(
            "body",
            "&'static str, String, Cow<str>, Box<str>",
            "200, text/plain; charset=utf-8",
        ),
        row(
            "body",
            "Vec<u8>, &'static [u8], Bytes, Cow<[u8]>",
            "200, application/octet-stream",
        ),
        row("body", "Html<T>", "200, text/html; charset=utf-8"),
        row(
            "body",
            "Json<T: Serialize>",
            "200, application/json (500 if serialisation fails)",
        ),
        row(
            "body",
            "Body (Body::from_stream / from(..))",
            "200, you choose headers; streams chunk by chunk",
        ),
        row("body", "Response / Response<B>", "sent as-is"),
        row("body", "NoContent", "204, no body"),
        row("body", "Redirect", "303 / 307 / 308 + location"),
        row("body", "()", "200, empty body"),
        row("body", "Result<T, E>", "T or E, both IntoResponse"),
        row(
            "part",
            "StatusCode (first in a tuple)",
            "replaces the status",
        ),
        row(
            "part",
            "[(HeaderName, HeaderValue); N], [(&str, &str); N]",
            "inserts headers (replaces same-name)",
        ),
        row("part", "HeaderMap", "inserts every header in the map"),
        row(
            "part",
            "AppendHeaders<I>",
            "APPENDS headers — repeated names kept (Set-Cookie)",
        ),
        row(
            "part",
            "Extension<T>",
            "stores a value in response extensions (for middleware)",
        ),
        row(
            "part",
            "your own type: impl IntoResponseParts",
            "whatever you write (Lesson 9)",
        ),
    ])
}

pub async fn create_with_location(Path(id): Path<u32>) -> Created<ApiPayload> {
    Created {
        location: format!("/items/{id}"),
        body: ApiPayload {
            served_to: format!("item-{id}"),
            payload_len: 0,
        },
    }
}
