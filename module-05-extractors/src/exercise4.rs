use axum::{
    Router,
    body::Bytes,
    extract::{FromRequest, Request, rejection::BytesRejection},
    http::{StatusCode, header},
    response::{IntoResponse, Json, Response},
    routing::get,
};

pub fn exercise4_routes() -> Router {
    Router::new().route("/csv", get(csv_decoder))
}

struct Csv(Vec<Vec<String>>);

enum CsvRejection {
    NoBody,
    BadBody(BytesRejection),
    WrongContentType,
    NotUtf8,
}

impl IntoResponse for CsvRejection {
    fn into_response(self) -> Response {
        match self {
            Self::NoBody => (StatusCode::BAD_REQUEST, "body required").into_response(),
            Self::BadBody(rejection) => rejection.into_response(),
            Self::WrongContentType => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "content type not allowed",
            )
                .into_response(),
            Self::NotUtf8 => (StatusCode::BAD_REQUEST, "not valid utf8 content").into_response(),
        }
    }
}

impl<S> FromRequest<S> for Csv
where
    S: Send + Sync,
{
    type Rejection = CsvRejection;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let is_csv = request
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("text/csv"));

        if !is_csv {
            return Err(CsvRejection::WrongContentType);
        }

        let bytes = Bytes::from_request(request, state)
            .await
            .map_err(CsvRejection::BadBody)?;

        let text = std::str::from_utf8(&bytes).map_err(|_| CsvRejection::NotUtf8)?;

        Ok(Csv(text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| {
                line.split(",")
                    .map(str::trim)
                    .map(String::from)
                    .collect::<Vec<String>>()
            })
            .collect()))
    }
}

async fn csv_decoder(Csv(csv): Csv) -> Json<serde_json::Value> {
    Json(serde_json::json!({"line_count": csv.len(), "lines": csv}))
}
