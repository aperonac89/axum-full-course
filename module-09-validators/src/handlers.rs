use crate::{error::ApiError, models::*};
use axum::{
    Extension, Router,
    body::{Body, Bytes},
    extract::{
        DefaultBodyLimit, Form, FromRef, FromRequest, FromRequestParts, Query, Request, State,
    },
    http::{HeaderMap, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Json, Response},
    routing::{get, post},
};
use axum_extra::extract::Cached;
use serde::{Deserialize, Serialize};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

pub fn build_app() -> Router {
    let state = AppState {
        config: Arc::new(Config {
            app_name: "axum-full-course",
            max_upload_bytes: 1024 * 1024,
        }),
        started: Arc::new(AtomicU64::new(0)),
    };

    Router::new()
        .route("/", get(dashboard))
        .route("/signup", post(signup))
        .route("/search", get(search))
        .route("/contact", post(contact))
        .route("/garde/signup", post(garde_signup))
        .route("/derive/json", post(derive_json))
        .route("/derive/lists/{id}", get(derive_list))
        .route("/derive/state", get(derive_state))
        // // Per-route limits override the global one below.
        .route(
            "/limits/tiny",
            post(body_size).layer(DefaultBodyLimit::max(8)),
        )
        .route("/limits/normal", post(body_size))
        .route(
            "/limits/big",
            post(body_size).layer(DefaultBodyLimit::max(1024 * 1024)),
        )
        .route("/either", post(either))
        .route("/cached", get(cached))
        .route("/uncached", get(uncached))
        .route(
            "/twice",
            post(twice).layer(middleware::from_fn(buffer_and_fingerprint)),
        )
        // // Global default for every route that does not override it.
        .layer(DefaultBodyLimit::max(1024))
        .method_not_allowed_fallback(method_not_allowed_error)
        .with_state(state)
}

async fn dashboard() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "module": "09 Validation and custom extractors",
        "lessons": [
            "POST /signup {json}            ValidatedJson<Signup> (validator, nested, custom rule)",
            "GET  /search?q=..              ValidatedQuery<SearchQuery>",
            "POST /contact {form}           ValidatedForm<Contact>",
            "POST /garde/signup {json}      garde instead of validator",
            "POST /derive/json {json}       #[derive(FromRequest)] AppJson<T>",
            "GET  /derive/lists/{id}?page=  #[derive(FromRequestParts)] bundle",
            "GET  /derive/state             #[derive(FromRef)] sub-state",
            "POST /limits/tiny|normal|big   DefaultBodyLimit (8 B / 1 KiB / 1 MiB)",
            "POST /either                   JsonOrForm<T>",
            "GET  /cached  GET /uncached    Cached<T> vs plain extractor",
            "POST /twice                    body buffered in middleware, read again"
        ]
    }))
}

#[axum::debug_handler]
async fn signup(
    ValidatedJson(input): ValidatedJson<Signup>,
) -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::CREATED,
        Json(
            serde_json::json!({"created": input.username, "email": input.email, "city": input.address.city}),
        ),
    )
}

async fn search(ValidatedQuery(input): ValidatedQuery<SearchQuery>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "q": input.q,
        "page": input.page.unwrap_or(1),
        "per_page": input.per_page.unwrap_or(20),
    }))
}

async fn contact(ValidatedForm(input): ValidatedForm<Contact>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "thanks": input.name,
        "reply_to": input.email
    }))
}

async fn method_not_allowed_error() -> Response {
    ApiError::MethodNotAllowed.into_response()
}

async fn garde_signup(Json(input): Json<GardeSignup>) -> Result<Json<serde_json::Value>, ApiError> {
    garde::Validate::validate(&input).map_err(ApiError::Garde)?;
    Ok(Json(
        serde_json::json!({"created": input.username, "newsletter": input.newsletter}),
    ))
}

// START OF LESSON 4
// Derive macros
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(ApiError))]
struct AppJson<T>(T);

#[derive(Debug, Deserialize)]
struct NewNote {
    title: String,
}

async fn derive_json(AppJson(note): AppJson<NewNote>) -> Json<serde_json::Value> {
    Json(serde_json::json!({"saved": note.title}))
}

#[derive(Debug, Deserialize)]
struct PageParams {
    page: Option<u32>,
    per_page: Option<u32>,
}

#[derive(FromRequestParts)]
struct ListRequest {
    #[from_request(via(axum::extract::Path))]
    id: u32,
    #[from_request(via(Query))]
    paging: PageParams,
    headers: HeaderMap,
}

async fn derive_list(request: ListRequest) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "id": request.id,
        "page": request.paging.page.unwrap_or(1),
        "per_page": &request.paging.per_page.unwrap_or(20),
        "user_agent": request.headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok())
    }))
}

#[derive(Debug, Serialize)]
struct Config {
    app_name: &'static str,
    max_upload_bytes: usize,
}

#[derive(Clone, FromRef)]
struct AppState {
    config: Arc<Config>,
    #[from_ref(skip)]
    started: Arc<AtomicU64>,
}

async fn derive_state(
    State(config): State<Arc<Config>>,
    State(whole): State<AppState>,
) -> Json<serde_json::Value> {
    let calls = whole.started.fetch_add(1, Ordering::Relaxed) + 1;
    Json(serde_json::json!({
        "config": &*config,
        "calls_so_far": calls
    }))
}
// END OF LESSON 4

// START OF LESSON 5
async fn body_size(
    body: Result<Bytes, axum::extract::rejection::BytesRejection>,
) -> Result<Json<serde_json::Value>, ApiError> {
    match body {
        Ok(bytes) => Ok(Json(serde_json::json!({"received_bytes": bytes.len() }))),
        Err(_) => Err(ApiError::TooLarge),
    }
}

// END OF LESSON 5

// START OF LESSON 6
struct JsonOrForm<T>(T);

impl<S, T> FromRequest<S> for JsonOrForm<T>
where
    S: Send + Sync,
    Json<T>: FromRequest<()>,
    Form<T>: FromRequest<()>,
    T: 'static,
{
    type Rejection = Response;

    async fn from_request(request: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let content_type = request
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");

        if content_type.starts_with("application/json") {
            let Json(value) = Json::<T>::from_request(request, &())
                .await
                .map_err(IntoResponse::into_response)?;
            Ok(JsonOrForm(value))
        } else if content_type.starts_with("application/x-www-form-urlencoded") {
            let Form(value) = Form::<T>::from_request(request, &())
                .await
                .map_err(IntoResponse::into_response)?;
            Ok(JsonOrForm(value))
        } else {
            Err(ApiError::UnsupportedMediaType.into_response())
        }
    }
}

#[derive(Debug, Deserialize)]
struct Greeting {
    name: String,
}

async fn either(JsonOrForm(input): JsonOrForm<Greeting>) -> String {
    format!("hello {}(from Json or Form version", input.name)
}
// END OF LESSON 6

// START OF LESSON 7
static LOOKUP: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
struct ExpensiveLookup(u64);

impl<S: Send + Sync> FromRequestParts<S> for ExpensiveLookup {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(ExpensiveLookup(LOOKUP.fetch_add(1, Ordering::SeqCst) + 1))
    }
}

async fn cached(
    Cached(first): Cached<ExpensiveLookup>,
    Cached(second): Cached<ExpensiveLookup>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "first": first.0,
        "second": second.0,
        "same_value": first.0 == second.0,
    }))
}

async fn uncached(first: ExpensiveLookup, second: ExpensiveLookup) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "first": first.0,
        "second": second.0,
        "same_value": first.0 == second.0
    }))
}

#[derive(Clone)]
struct BodyCheckSum(u64);

async fn buffer_and_fingerprint(request: Request, next: Next) -> Result<Response, ApiError> {
    let (parts, body) = request.into_parts();
    let bytes = axum::body::to_bytes(body, 64 * 1024)
        .await
        .map_err(|_| ApiError::TooLarge)?;
    let checksum = fnv1a(&bytes);
    let mut request = Request::from_parts(parts, Body::from(bytes));
    request.extensions_mut().insert(BodyCheckSum(checksum));
    Ok(next.run(request).await)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

async fn twice(
    Extension(checksum): Extension<BodyCheckSum>,
    body: String,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "checksum_from_middleware": format!("{:016x}", checksum.0),
        "body_seen_by_handler": body,
        "checksum_matches": fnv1a(body.as_bytes()) == checksum.0,
    }))
}
// END OF LESSON 7

#[cfg(test)]
mod tests {
    use super::*;
    use tower::ServiceExt;

    async fn send(request: axum::http::Request<Body>) -> (StatusCode, String) {
        let response = build_app().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    fn json_post(path: &str, body: &str) -> axum::http::Request<Body> {
        axum::http::Request::post(path)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    const GOOD: &str = r#"{"username":"asha","email":"asha@example.com","age":30,"password":"hunter2hunter","address":{"city":"Surat","zip":"395007"}}"#;

    #[tokio::test]
    async fn vaild_signup_is_created() {
        let (status, body) = send(json_post("/signup", GOOD)).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }

    #[tokio::test]
    async fn invalid_signup_list_every_broken_field_including_nested() {
        let bad = r#"{"username":"a","email":"nope","age":5,"password":"short","address":{"city":"S","zip":"1"}}"#;
        let (status, body) = send(json_post("/signup", bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        for field in [
            "username",
            "email",
            "age",
            "password",
            "address.city",
            "address.zip",
        ] {
            assert!(body.contains(field), "missing {field} in {body}")
        }
    }
}
