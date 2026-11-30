use axum::{
    Router,
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Json, Response},
    routing::get,
};

pub fn exercise3_routes() -> Router {
    Router::new().route("/request", get(request_id))
}

struct RequestId(String);

enum RequestIdRejection {
    NoRequestId,
    MalformedRequestId,
}

impl IntoResponse for RequestIdRejection {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NoRequestId => (StatusCode::BAD_REQUEST, "no request id provided"),
            Self::MalformedRequestId => (StatusCode::UNPROCESSABLE_ENTITY, "request id malformed"),
        };

        (status, Json(serde_json::json!({"error": message }))).into_response()
    }
}

impl<S> FromRequestParts<S> for RequestId
where
    S: Send + Sync,
{
    type Rejection = RequestIdRejection;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let request_id = parts
            .headers
            .get("x-request-id")
            .ok_or(RequestIdRejection::NoRequestId)?
            .to_str()
            .map_err(|_| RequestIdRejection::MalformedRequestId)?;

        if !request_id.starts_with("rid_") {
            Err(RequestIdRejection::MalformedRequestId)
        } else {
            Ok(RequestId(request_id.to_string()))
        }
    }
}

async fn request_id(RequestId(rid): RequestId) -> String {
    format!("Request id: {rid}")
}
