use std::net::SocketAddr;

use axum::{
    Router,
    body::Bytes,
    extract::{
        ConnectInfo, FromRequest, FromRequestParts, OptionalFromRequestParts, Request,
        rejection::BytesRejection,
    },
    http::{StatusCode, header, request::Parts},
    response::{IntoResponse, Json, Response},
    routing::{get, post},
};

struct ApiKey(String);

enum ApiKeyRejection {
    Missing,
    Malformed,
}

impl IntoResponse for ApiKeyRejection {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Missing => (StatusCode::UNAUTHORIZED, "missing x-api-key header"),
            Self::Malformed => (
                StatusCode::BAD_REQUEST,
                "x-api-key must look like ak_xxxxxxx",
            ),
        };
        (status, Json(serde_json::json!({"error": message}))).into_response()
    }
}

impl<S> FromRequestParts<S> for ApiKey
where
    S: Send + Sync,
{
    type Rejection = ApiKeyRejection;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let value = parts
            .headers
            .get("x-api-key")
            .ok_or(ApiKeyRejection::Missing)?
            .to_str()
            .map_err(|_| ApiKeyRejection::Malformed)?;

        if value.starts_with("ak_") && value.len() >= 8 {
            Ok(ApiKey(value.to_string()))
        } else {
            Err(ApiKeyRejection::Malformed)
        }
    }
}

impl<S> OptionalFromRequestParts<S> for ApiKey
where
    S: Send + Sync,
{
    type Rejection = ApiKeyRejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        if parts.headers.contains_key("x-api-key") {
            <ApiKey as FromRequestParts<S>>::from_request_parts(parts, state)
                .await
                .map(Some)
        } else {
            Ok(None)
        }
    }
}

pub fn lesson9_routes() -> Router {
    Router::new()
        .route("/api-key", get(needs_api_key))
        .route("/api-key-optional", get(maybe_api_key))
        .route("/lines", post(plain_lines))
        .route("/client", get(client_summary))
}

async fn needs_api_key(ApiKey(key): ApiKey) -> String {
    format!("welcome, key {key}\n")
}

async fn maybe_api_key(key: Option<ApiKey>) -> String {
    match key {
        Some(ApiKey(key)) => format!("hello key holder {key}\n"),
        None => "Hello anonymous user\n".to_string(),
    }
}

struct PlainLines(Vec<String>);

enum PlainLinesRejection {
    WrongContentType,
    BadBody(BytesRejection),
    NotUtf8,
}

impl IntoResponse for PlainLinesRejection {
    fn into_response(self) -> Response {
        match self {
            Self::WrongContentType => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "expected content-type: text/plain\n",
            )
                .into_response(),
            Self::BadBody(rejection) => rejection.into_response(),
            Self::NotUtf8 => {
                (StatusCode::BAD_REQUEST, "body is not a valid utf8\n").into_response()
            }
        }
    }
}

impl<S> FromRequest<S> for PlainLines
where
    S: Send + Sync,
{
    type Rejection = PlainLinesRejection;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let is_text = request
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("text/plain"));

        if !is_text {
            return Err(PlainLinesRejection::WrongContentType);
        }

        let bytes = Bytes::from_request(request, state)
            .await
            .map_err(PlainLinesRejection::BadBody)?;

        let text = std::str::from_utf8(&bytes).map_err(|_| PlainLinesRejection::NotUtf8)?;

        Ok(PlainLines(
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(String::from)
                .collect(),
        ))
    }
}

async fn plain_lines(PlainLines(lines): PlainLines) -> Json<serde_json::Value> {
    Json(serde_json::json!({"line_count": lines.len(), "lines": lines}))
}

struct ClientInfo {
    addr: SocketAddr,
    user_agent: String,
}

impl<S> FromRequestParts<S> for ClientInfo
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ConnectInfo(addr) = ConnectInfo::<SocketAddr>::from_request_parts(parts, state)
            .await
            .map_err(IntoResponse::into_response)?;

        let user_agent = parts
            .headers
            .get(header::USER_AGENT)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("unknown")
            .to_string();

        Ok(ClientInfo { addr, user_agent })
    }
}

async fn client_summary() {
    todo!()
}
