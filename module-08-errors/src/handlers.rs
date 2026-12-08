use crate::error::{ApiResult, AppError, ErrorInfo};
use anyhow::Context;
use axum::{
    BoxError,
    extract::{
        FromRequest, Path, Query, Request, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{StatusCode, Uri},
    middleware::Next,
    response::{ErrorResponse, IntoResponse, Json, Response},
};
use axum_extra::extract::WithRejection;
use serde::Deserialize;
use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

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

// START of lesson 5
// 404
pub async fn global_not_found(uri: Uri) -> ApiResult<Json<serde_json::Value>> {
    Err(AppError::RouteNotFound(uri.path().to_string()))
}

// 405
pub async fn method_not_allowed() -> ApiResult<Json<serde_json::Value>> {
    Err(AppError::MethodNotAllowed)
}
// END of lesson 5

// START of lesson 6
pub async fn slow_handler() -> String {
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
    "Three full seconds - you never saw thi\n".to_string()
}

pub async fn timeout_problem(error: BoxError) -> ApiResult<Json<serde_json::Value>> {
    match error.downcast_ref::<tower::timeout::error::Elapsed>() {
        Some(_) => Err(AppError::Timeout),
        None => Err(AppError::StorageDown(
            "A tower service failed underneath the request".to_string(),
        )),
    }
}
// END of lesson 6

// START of lesson 7
impl From<std::num::ParseIntError> for AppError {
    fn from(error: std::num::ParseIntError) -> Self {
        AppError::BadRequest(format!("not a number: {error}"))
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::NotFound => AppError::NotFound(0),
            _ => {
                eprintln!("io error: {error}");
                AppError::Internal
            }
        }
    }
}

impl From<PathRejection> for AppError {
    fn from(rejection: PathRejection) -> Self {
        AppError::BadRequest(rejection.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(rejection: QueryRejection) -> Self {
        AppError::BadRequest(rejection.body_text())
    }
}

pub async fn parse_number(Path(text): Path<String>) -> ApiResult<Json<i64>> {
    let number: i64 = text.parse()?;
    Ok(Json(number))
}

pub async fn read_file(Path(name): Path<String>) -> ApiResult<Json<String>> {
    if name != "noted.txt" && name != "secrets.txt" {
        return Err(AppError::BadRequest(
            "only notes.txt or secrets.txt are readable here".to_string(),
        ));
    }

    let txt = std::fs::read_to_string(format!("/definetely/not/here.{name}"))?;
    Ok(Json(txt))
}

pub async fn typed_id(
    WithRejection(Path(id), _): WithRejection<Path<u32>, AppError>,
) -> ApiResult<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({"id": id})))
}

#[derive(Deserialize)]
pub struct Limit {
    n: u32,
}

pub async fn limited(
    WithRejection(Query(limit), _): WithRejection<Query<Limit>, AppError>,
) -> ApiResult<Json<serde_json::Value>> {
    if limit.n > 100 {
        return Err(AppError::BadRequest("n must be at most 100".to_string()));
    }

    Ok(Json(serde_json::json!({"n": limit.n })))
}

pub async fn quick_error() -> Result<&'static str, (StatusCode, &'static str)> {
    Err((
        StatusCode::IM_A_TEAPOT,
        "short and simple - i am not machine readable\n",
    ))
}

pub async fn error_response_demo() -> Result<String, ErrorResponse> {
    let n: i32 = "12"
        .parse()
        .map_err(|_| (StatusCode::BAD_REQUEST, "bad number"))?;
    if n > 10 {
        Err(AppError::BadRequest(format!("{n} is greater than 10")))?;
    }
    Ok("not reached".to_string())
}
// END of lesson 7

// START of lesson 8
// Que hace exactamente el if
pub async fn log_errors(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let response = next.run(request).await;
    if let Some(info) = response.extensions().get::<ErrorInfo>() {
        eprintln!(
            "[error] {method} {path} -> {} ({})",
            info.status, info.message
        );
    }
    response
}

pub fn panic_to_problem(payload: Box<dyn Any + Send + 'static>) -> Response {
    let text = payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".to_string());
    eprintln!("[panic] {text}");
    AppError::Internal.into_response()
}

pub async fn always_panics() -> String {
    let numbers: Vec<u8> = Vec::new();
    let first = numbers[0];
    format!("unreachable: {first}")
}
// END of lesson 8

// START of lesson 9
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }

    pub fn not_found(what: &str) -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "not_found",
            format!("{what} was not found"),
        )
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "bad_request", message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(serde_json::json!({"code": self.code, "message": self.message})),
        )
            .into_response()
    }
}

pub async fn custom_order(Path(id): Path<u32>) -> Result<Json<serde_json::Value>, ApiError> {
    match id {
        0 => Err(ApiError::bad_request(format!("order ids start at id 1"))),
        13 => Err(ApiError::new(
            StatusCode::CONFLICT,
            "order_locked",
            "order 13 is locked to another user",
        )),
        1..=10 => Ok(Json(serde_json::json!({"id": id, "state": "shipped" }))),
        _ => Err(ApiError::not_found(&format!("order {id}"))),
    }
}

pub struct ApiJson<T>(T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    Json<T>: FromRequest<S, Rejection = JsonRejection>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(ApiJson(value)),
            Err(rejection) => Err(ApiError::new(
                rejection.status(),
                "invalid_json",
                rejection.body_text(),
            )),
        }
    }
}

#[derive(Deserialize)]
pub struct CustomBody {
    pub name: String,
}

pub async fn custom_body(ApiJson(body): ApiJson<CustomBody>) -> Json<serde_json::Value> {
    Json(serde_json::json!({"hello": body.name}))
}
// END of lesson 9
//
// SART of ex 1
#[derive(Clone)]
pub struct AppState {
    pub counter: Arc<AtomicUsize>,
}

pub fn state() -> AppState {
    AppState {
        counter: Arc::new(AtomicUsize::new(0)),
    }
}
pub async fn counter(State(state): State<AppState>) -> Result<Json<usize>, (StatusCode, String)> {
    if state.counter.load(Ordering::Relaxed) == 2 {
        Err((
            StatusCode::TOO_MANY_REQUESTS,
            "Not possible to call this endpoint more than twice".to_string(),
        ))
    } else {
        Ok(Json(state.counter.fetch_add(1, Ordering::Relaxed) + 1))
    }
}
// END of ex 1

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Router,
        body::Body,
        routing::{get, post},
    };
    use tower::ServiceExt;

    fn app() -> Router {
        Router::new()
            .route("/parse/{text}", get(parse_number))
            .route("/custom/orders/{id}", get(custom_order))
            .route("/custom/body", post(custom_body))
            .fallback(global_not_found)
    }

    async fn call(request: axum::http::Request<Body>) -> (StatusCode, String) {
        let response = app().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn parse_error_becomes_problem_json() {
        let (status, body) = call(
            axum::http::Request::get("/parse/abc")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body.contains("invalid-request"));
    }

    #[tokio::test]
    async fn fallback_names_the_missing_route() {
        let (status, body) = call(
            axum::http::Request::get("/nope")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("/nope"));
    }

    #[tokio::test]
    async fn api_error_uses_stable_codes() {
        let (status, body) = call(
            axum::http::Request::get("/custom/orders/13")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(body.contains("order_locked"));
    }

    #[tokio::test]
    async fn api_json_rejection_is_custom() {
        let request = axum::http::Request::post("/custom/body")
            .header("content-type", "application/json")
            .body(Body::from("{bad"))
            .unwrap();
        let (status, body) = call(request).await;
        assert!(status.is_client_error());
        assert!(body.contains("invalid_json"));
    }
}
