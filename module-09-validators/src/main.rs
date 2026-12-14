mod error;
mod handlers;
mod models;
mod test;

use crate::handlers::build_app;

#[tokio::main]
async fn main() {
    let port = std::env::var("AXUM_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(3009);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap_or_else(|error| panic!("not possible to bind to port {port}: {error}"));

    axum::serve(listener, build_app())
        .await
        .expect("server stopped unexpectedly");
}
