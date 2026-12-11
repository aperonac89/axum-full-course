use std::collections::BTreeMap;

use axum::{
    extract::rejection::{FormRejection, JsonRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use thiserror::Error;
use validator::{ValidationErrors, ValidationErrorsKind};

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("invalid json body: {0}")]
    Json(#[from] JsonRejection),
    #[error("invalid query string: {0}")]
    Query(#[from] QueryRejection),
    #[error("invalid form body: {0}")]
    Form(#[from] FormRejection),
    #[error("validation failed")]
    Validation(#[from] ValidationErrors),
    #[error("validation failed")]
    Garde(garde::Report),
    #[error("send application/json or application/x-www-form-urlencoded")]
    UnsupportedMediaType,
    #[error("request body too large")]
    TooLarge,
    #[error("method not allowed")]
    MethodNotAllowed,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match &self {
            Self::Validation(errors) => {
                let mut fields = BTreeMap::new();
                flatten_validator_errors("", errors, &mut fields);
                validation_response(fields)
            }
            Self::Garde(report) => {
                let mut fields: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for (path, error) in report.iter() {
                    fields
                        .entry(path.to_string())
                        .or_default()
                        .push(error.to_string())
                }
                validation_response(fields)
            }
            Self::Json(rejection) => {
                simple("invalid_json", rejection.status(), rejection.body_text())
            }
            Self::Query(rejection) => {
                simple("invalid_query", rejection.status(), rejection.body_text())
            }
            Self::Form(rejection) => {
                simple("invalid_form", rejection.status(), rejection.body_text())
            }
            Self::UnsupportedMediaType => simple(
                "unsupported_media_type",
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                self.to_string(),
            ),
            Self::TooLarge => simple(
                "payload_too_big",
                StatusCode::PAYLOAD_TOO_LARGE,
                self.to_string(),
            ),
            Self::MethodNotAllowed => simple(
                "method_not_allowed",
                StatusCode::METHOD_NOT_ALLOWED,
                self.to_string(),
            ),
        }
    }
}

fn simple(code: &'static str, status: StatusCode, message: String) -> Response {
    (
        status,
        Json(serde_json::json!({"error": code, "message": message})),
    )
        .into_response()
}

fn validation_response(fields: BTreeMap<String, Vec<String>>) -> Response {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(serde_json::json!({"error": "validation_failed", "fields": fields})),
    )
        .into_response()
}

fn flatten_validator_errors(
    prefix: &str,
    error: &ValidationErrors,
    out: &mut BTreeMap<String, Vec<String>>,
) {
    for (field, kind) in error.errors() {
        let path = if prefix.is_empty() {
            field.to_string()
        } else {
            format!("{prefix}.{field}")
        };
        match kind {
            ValidationErrorsKind::Field(list) => {
                let message = list
                    .iter()
                    .map(|error| {
                        error
                            .message
                            .as_ref()
                            .map(|m| m.to_string())
                            .unwrap_or_else(|| error.code.to_string())
                    })
                    .collect();
                out.insert(path, message);
            }
            ValidationErrorsKind::Struct(inner) => flatten_validator_errors(&path, inner, out),
            ValidationErrorsKind::List(items) => {
                for (index, inner) in items {
                    flatten_validator_errors(&format!("{path}[{index}]"), inner, out);
                }
            }
        }
    }
}
