use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Json, Response},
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
}

#[derive(Serialize)]
pub struct Meta {
    module: u8,
    api_version: &'static str,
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
            },
        };
        ([("x-api-version", "v1")], Json(body)).into_response()
    }
}

pub async fn envelop_demo() -> ApiEnvelope<Vec<&'static str>> {
    ApiEnvelope {
        data: vec!["extractors", "responses", "state"],
    }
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
