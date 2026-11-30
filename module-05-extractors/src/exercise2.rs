use axum::{Router, routing::get};
use axum_extra::{TypedHeader, headers::UserAgent};

pub fn exercise2_routes() -> Router {
    Router::new().route("/typed-header", get(typed_header))
}

async fn typed_header(agent: Option<TypedHeader<UserAgent>>) -> String {
    match agent {
        Some(TypedHeader(ag_header)) => format!("user-agent: {ag_header}"),
        None => "agent unknown".to_string(),
    }
}
