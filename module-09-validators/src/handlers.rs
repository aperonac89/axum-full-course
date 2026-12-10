use axum::{Router, response::Json, routing::get};

pub fn build_app() -> Router {
    Router::new().route("/", get(dashboard))
    // .route("/signup", post(signup))
    // .route("/search", get(search))
    // .route("/contact", post(contact))
    // .route("/garde/signup", post(garde_signup))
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
