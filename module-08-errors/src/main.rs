mod error;
mod handlers;

use crate::handlers::*;
use axum::{
    Router,
    routing::{get, post},
};

#[tokio::main]
async fn main() {
    let app: Router = Router::new()
        .route("/", get(handlers::dashboard))
        .route("/notes/{id}", get(handlers::read_notes))
        .route("/divide", post(handlers::divide))
        .route("/give-up", post(handlers::give_up))
        .route("/strict-echo", post(handlers::strict_echo));
    // ---- Lesson 7: more conversions ---------------------------------
    // .route("/parse/{text}", get(parse_number))
    // .route("/read-file/{name}", get(read_file))
    // .route("/typed-id/{id}", get(typed_id))
    // .route("/limit", get(limited))
    // .route("/quick-error", get(quick_error))
    // .route("/error-response", get(error_response_demo))
    // ---- Lesson 8: panics and error logging -------------------------
    // .route("/panic", get(always_panics))
    // ---- Lesson 9: your own error flavor ----------------------------
    // .route("/custom/orders/{id}", get(custom_order))
    // .route("/custom/body", post(custom_body))
    // Lesson 6: fallible-service demo: /slow gets a 1-second
    // TimeoutLayer, and HandleErrorLayer OUTSIDE it turns the timeout
    // BoxError into problem JSON. Layer order matters (verified from
    // axum's middleware docs: each new layer wraps all previous layers,
    // so the LAST-added layer is the OUTERMOST): HandleErrorLayer is
    // added last, so it sits around TimeoutLayer and CATCHES its
    // Elapsed error. Reversed, the timeout would escape past the
    // error layer and never reach our converter.
    // .route(
    //     "/slow",
    //     get(slow_handler)
    //         .layer(tower::timeout::TimeoutLayer::new(Duration::from_secs(1)))
    //         .layer(HandleErrorLayer::new(timeout_problem)),
    // )
    // // Lesson 5: ANY unmatched path answers as a problem JSON, from the
    // // same error conversion by returning AppError from the fallback.
    // .fallback(global_not_found)
    // // Lesson 5b: a 405 in the same problem shape.
    // .method_not_allowed_fallback(method_not_allowed)
    // // Lesson 8: layers run outside-in; the LAST one added is outermost.
    // // The logger must see responses produced by the panic catcher, so the
    // // catcher is added FIRST (inner) and the logger after it (outer).
    // .layer(CatchPanicLayer::custom(panic_to_problem))
    // .layer(middleware::from_fn(log_errors));;

    let port = std::env::var("AXUM_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(3008);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap_or_else(|error| panic!("not possible to bind to the port {port}: {error}"));

    axum::serve(listener, app)
        .await
        .expect("server stopper unexpectedly");
}
