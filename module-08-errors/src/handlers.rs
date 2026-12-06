use crate::error::{ApiResult, AppError};
use anyhow::Context;
use axum::{
    extract::{Path, rejection::JsonRejection},
    response::{IntoResponse, Json, Response},
};
use axum_extra::extract::WithRejection;
use serde::Deserialize;

pub async fn dashboard() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "module": "08 Error handling",
        "lessons": [
            "GET  /notes/{id}     Result<_, AppError> — 404 problem for missing",
            "POST /divide {json}  domain rule as Err(BadRequest) — problem 400",
            "POST /give-up {json} the anyhow escape hatch (500)",
            "POST /strict-echo {json} WithRejection: 422 problem on bad body",
            "GET  /slow           TimeoutLayer -> 504 problem (handled service error)",
            "ANY  /whatever       the global 404 problem JSON",
            "GET  /parse/{text}   From<ParseIntError> -> 400 problem",
            "GET  /read-file/{n}  From<io::Error> -> 404 or 500 problem",
            "GET  /typed-id/{id}  WithRejection<Path<u32>> -> 400 problem",
            "GET  /limit?n=..     WithRejection<Query<..>> -> 400 problem",
            "GET  /quick-error    Result<_, (StatusCode, &str)> quick style",
            "GET  /error-response ErrorResponse + ? on mixed error types",
            "GET  /panic          CatchPanicLayer -> 500 problem",
            "GET  /custom/orders/{id}  ApiError builder (second flavor)",
            "POST /custom/body {json}  ApiJson<T> custom extractor + rejection"
        ]
    }))
}

// START  of Lesson 2
// Fake database in menory
pub fn fake_db_has(id: u64) -> bool {
    id == 1 || id == 2
}

fn load_note(id: u64) -> Result<serde_json::Value, AppError> {
    if fake_db_has(id) {
        Ok(serde_json::json!({"id": id, "title": "a stored note"}))
    } else {
        Err(AppError::NotFound(id))
    }
}

pub async fn read_notes(Path(id): Path<u64>) -> ApiResult<Json<serde_json::Value>> {
    let note = load_note(id)?;
    Ok(Json(note))
}

#[derive(Deserialize)]
pub struct Division {
    a: i64,
    b: i64,
}

pub async fn divide(division_input: Json<Division>) -> ApiResult<Json<serde_json::Value>> {
    if division_input.b == 0 {
        return Err(AppError::BadRequest("cannot divide by zero".to_string()));
    }
    let ratio = division_input.a as f64 / division_input.b as f64;
    Ok(Json(serde_json::json!({
        "a": division_input.a,
        "b": division_input.b,
        "ratio": ratio
    })))
}
// END of Lesson 2

// START Lesson 3
pub struct AnyhowError(anyhow::Error);

impl From<anyhow::Error> for AnyhowError {
    fn from(error: anyhow::Error) -> Self {
        AnyhowError(error)
    }
}

impl IntoResponse for AnyhowError {
    fn into_response(self) -> Response {
        eprintln!("internal(anyhow): {:#}", self.0);
        AppError::Internal.into_response()
    }
}

fn dangerous_math(input: &Division) -> anyhow::Result<serde_json::Value> {
    if input.b < 0 {
        anyhow::bail!("negative operands are not accepted (b = {})", input.b);
    }

    let sum = input
        .a
        .checked_add(input.b)
        .context("integer overflow while computing the sum")?;

    Ok(serde_json::json!({"sum": sum}))
}

pub async fn give_up(Json(input): Json<Division>) -> Result<Json<serde_json::Value>, AnyhowError> {
    let value = dangerous_math(&input)?;
    Ok(Json(value))
}
// END of lesson 3

// START of lesson 4
impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::BodyRejected(rejection.body_text())
    }
}

pub async fn strict_echo(
    WithRejection(input, _): WithRejection<Json<StrictEcho>, AppError>,
) -> ApiResult<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({"echoed": input.echo})))
}

#[derive(Deserialize)]
pub struct StrictEcho {
    echo: String,
}
// END of lesson 4
