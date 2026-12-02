use axum::{
    extract::Path,
    http::{HeaderName, HeaderValue},
    response::Json,
};
use serde::Serialize;

#[derive(Serialize)]
pub struct ApiPayload {
    pub served_to: String,
    pub payload_len: usize,
}

impl ApiPayload {
    fn served(
        served_to: &str,
        payload_len: usize,
    ) -> ([(HeaderName, HeaderValue); 1], Json<ApiPayload>) {
        (
            [(
                HeaderName::from_static("x-api-version"),
                HeaderValue::from_static("v1"),
            )],
            Json(ApiPayload {
                served_to: served_to.to_string(),
                payload_len,
            }),
        )
    }
}

pub async fn custom_type(
    Path(name): Path<String>,
) -> ([(HeaderName, HeaderValue); 1], Json<ApiPayload>) {
    ApiPayload::served(&name, name.len())
}
