use axum::{
    http::{HeaderName, HeaderValue, StatusCode},
    response::{AppendHeaders, IntoResponseParts},
};

pub struct TraceId {
    id: String,
}

impl IntoResponseParts for TraceId {
    type Error = std::convert::Infallible;

    fn into_response_parts(
        self,
        mut res: axum::response::ResponseParts,
    ) -> Result<axum::response::ResponseParts, Self::Error> {
        res.headers_mut().insert(
            HeaderName::from_static("x-trace-id"),
            HeaderValue::from_str(&self.id)
                .unwrap_or_else(|_| HeaderValue::from_static("trace-unavailable")),
        );
        Ok(res)
    }
}

pub async fn stamped_headers() -> (
    StatusCode,
    TraceId,
    AppendHeaders<[(HeaderName, HeaderValue); 2]>,
    &'static str,
) {
    (
        StatusCode::IM_A_TEAPOT,
        TraceId {
            id: "trace-42".to_string(),
        },
        AppendHeaders([
            (
                HeaderName::from_static("x-deprecation"),
                HeaderValue::from_static("sunsets in v2"),
            ),
            (
                HeaderName::from_static("x-course-module"),
                HeaderValue::from_static("06"),
            ),
        ]),
        "one body, headers: x-trace-id, 2 append headers, ",
    )
}
