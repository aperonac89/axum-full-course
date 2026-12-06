use axum::response::Json;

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
