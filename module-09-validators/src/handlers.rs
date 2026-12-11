use crate::{error::ApiError, models::*};
use axum::{
    Router,
    http::StatusCode,
    response::{IntoResponse, Json, Response},
    routing::{get, post},
};

pub fn build_app() -> Router {
    Router::new()
        .route("/", get(dashboard))
        .route("/signup", post(signup))
        .route("/search", get(search))
        .route("/contact", post(contact))
        .route("/garde/signup", post(garde_signup))
        // .route("/derive/json", post(derive_json))
        // .route("/derive/lists/{id}", get(derive_list))
        // .route("/derive/state", get(derive_state))
        // // Per-route limits override the global one below.
        // .route("/limits/tiny", post(body_size).layer(DefaultBodyLimit::max(8)))
        // .route("/limits/normal", post(body_size))
        // .route("/limits/big", post(body_size).layer(DefaultBodyLimit::max(1024 * 1024)))
        // .route("/either", post(either))
        // .route("/cached", get(cached))
        // .route("/uncached", get(uncached))
        // .route("/twice", post(twice).layer(middleware::from_fn(buffer_and_fingerprint)))
        // // Global default for every route that does not override it.
        // .layer(DefaultBodyLimit::max(1024))
        .method_not_allowed_fallback(method_not_allowed_error)
    // .with_state(state)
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
