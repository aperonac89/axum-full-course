use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, IntoResponseParts, Json, Response, ResponseParts},
};
use serde::Serialize;

pub struct Created<T> {
    pub location: String,
    pub body: T,
}

impl<T: Serialize> IntoResponse for Created<T> {
    fn into_response(self) -> Response {
        match HeaderValue::from_str(&self.location) {
            Ok(location) => (
                StatusCode::CREATED,
                [(header::LOCATION, location)],
                Json(self.body),
            )
                .into_response(),
            Err(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "invalid location header").into_response()
            }
        }
    }
}

pub struct ApiEnvelope<T> {
    data: T,
    page: Option<u32>,
    total: Option<u32>,
}

#[derive(Serialize)]
pub struct Meta {
    module: u8,
    api_version: &'static str,
    // Exercise 2
    page: Option<u32>,
    total: Option<u32>,
}

#[derive(Serialize)]
struct EnvelopBody<T> {
    data: T,
    meta: Meta,
}

impl<T: Serialize> IntoResponse for ApiEnvelope<T> {
    fn into_response(self) -> Response {
        let body = EnvelopBody {
            data: self.data,
            meta: Meta {
                module: 6,
                api_version: "v1",
                page: self.page,
                total: self.total,
            },
        };
        ([("x-api-version", "v1")], Json(body)).into_response()
    }
}

pub async fn envelop_demo() -> (Etag, ApiEnvelope<Vec<&'static str>>) {
    (
        Etag("envelop-v1".into()),
        ApiEnvelope {
            data: vec!["extractors", "responses", "state"],
            page: Some(1),
            total: Some(10),
        },
    )
}

pub struct Csv(Vec<Vec<String>>);

impl IntoResponse for Csv {
    fn into_response(self) -> Response {
        let text: String = self
            .0
            .iter()
            .map(|row| row.join(","))
            .collect::<Vec<_>>()
            .join("\n");

        (
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"report.csv\"",
                ),
            ],
            text + "\n",
        )
            .into_response()
    }
}

pub async fn csv_report() -> Csv {
    Csv(vec![
        vec!["module".into(), "topic".into()],
        vec!["5".into(), "extractors".into()],
        vec!["6".into(), "responses".into()],
    ])
}

// Exercise 3
pub struct Etag(pub String);

impl IntoResponseParts for Etag {
    type Error = (StatusCode, &'static str);

    fn into_response_parts(self, mut res: ResponseParts) -> Result<ResponseParts, Self::Error> {
        if self.0.contains('"') {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "etag must not contain quotation marks",
            ));
        }

        let value = HeaderValue::from_str(&format!("\"{}\"", self.0))
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "invalid etag value"))?;

        res.headers_mut().insert(header::ETAG, value);
        Ok(res)
    }
}
