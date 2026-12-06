use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

// Lesson 1
#[derive(Clone)]
pub struct ErrorInfo {
    pub status: u16,
    pub message: String,
}

#[derive(Error, Debug)]
enum AppError {
    /// The row was not there;
    #[error("resource {0} not found")]
    NotFound(u64),
    /// The client's intput is wrong
    #[error("bad request: {0}")]
    BadRequest(String),
    /// A service broke underneath the request; carries an internal why.
    #[error("service unavailable: {0}")]
    StorageDown(String),
    /// The extraction of any body went wrong (Module 05 rejection family).
    #[error("request body rejected: {0}")]
    BodyRejected(String),
    /// The deadline fired before an answer existed (tower Timeout lesson).
    #[error("request timeout")]
    Timeout,
    /// Everything unclassified — never leak internals with detail!
    #[error("internal error")]
    Internal,
    /// No route matched this path (the global fallback).
    #[error("route {0} not found")]
    RouteNotFound(String),
    /// The path exists but not for this method.
    #[error("method not allowed")]
    MethodNotAllowed,
}

impl AppError {
    fn status_and_type(&self) -> (StatusCode, &'static str) {
        match self {
            Self::NotFound(_) => (StatusCode::NOT_FOUND, "resource-not-found"),
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, "invalid-request"),
            Self::StorageDown(_) => (StatusCode::SERVICE_UNAVAILABLE, "storage-unavailable"),
            Self::BodyRejected(_) => (StatusCode::UNPROCESSABLE_ENTITY, "invalid-body"),
            Self::Timeout => (StatusCode::GATEWAY_TIMEOUT, "request-timeout"),
            Self::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
            Self::RouteNotFound(_) => (StatusCode::NOT_FOUND, "route-not-found"),
            Self::MethodNotAllowed => (StatusCode::METHOD_NOT_ALLOWED, "method-not-allowed"),
        }
    }
}

#[derive(Serialize)]
pub struct Problem {
    #[serde(rename = "type")]
    pub problem_type: String,
    pub title: String,
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, problem_type) = self.status_and_type();
        let detail = match &self {
            AppError::NotFound(id) => Some(format!("looked up row [{id}]")),
            AppError::BadRequest(msg) => Some(msg.clone()),
            AppError::StorageDown(msg) => Some(msg.clone()),
            AppError::BodyRejected(msg) => Some(msg.clone()),
            AppError::Timeout => Some("the server gave up before an answer existed".to_string()),
            AppError::Internal => Some("some error is present from us, try later".to_string()),
            AppError::RouteNotFound(path) => Some(format!("no route with path {path}")),
            AppError::MethodNotAllowed => {
                Some("this path doesnt allow the method provided".to_string())
            }
        };

        let problem = Problem {
            problem_type: format!("https://axum-course.dev/problems/{problem_type}"),
            title: self.to_string(),
            status: status.as_u16(),
            detail,
        };

        let marker = ErrorInfo {
            status: status.as_u16(),
            message: self.to_string(),
        };

        let mut response = (
            status,
            [(
                header::CONTENT_TYPE,
                "content-type: application/problem+json",
            )],
            serde_json::to_string(&problem)
                .unwrap_or_else(|_| r#"{"title":"serialization problem"}"#.to_string()),
        )
            .into_response();

        response.extensions_mut().insert(marker);
        response
    }
}

pub type ApiStatus<T> = Result<T, AppError>;
// End of lesson 1
// We also include ErrorInfo from lesson 8 to make it pass and test it

// Lesson 2

// End of Lesson 2
