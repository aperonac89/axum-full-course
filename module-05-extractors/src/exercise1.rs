use axum::{Router, extract::Path, routing::get};

pub fn exercise1_routes() -> Router {
    Router::new().route("/multiply/{a}/{b}", get(multiplication))
}

async fn multiplication(Path((num1, num2)): Path<(u16, u16)>) -> String {
    format!("result = {}", num1 * num2)
}
