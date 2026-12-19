use axum::{
    BoxError, Router,
    body::Body,
    error_handling::HandleErrorLayer,
    extract::{Path, Request},
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Json, Response},
    routing::{get, post},
};

use std::{
    convert::Infallible,
    future::{Future, Ready, ready},
    pin::Pin,
    task::{Context, Poll},
    time::{Duration, Instant},
};

use tower::{Layer, Service, ServiceBuilder, ServiceExt, limit::GlobalConcurrencyLimitLayer};

pub fn build_app() -> Router {
    let logged = Router::new()
        .route("/hello", get(|| async { "Hello from behind LogLayer\n" }))
        .layer(LogLayer { label: "log-layer" });

    Router::new()
        .route("/", get(dashboard))
        // Lesson 1: mount a hand-written Service on one path.
        .route_service("/raw-service", EchoPathService)
        // Lesson 2
        .nest("/logged", logged)
        // Lesson 3
        .nest("/order/router", order_router_style())
        .nest("/order/builder", order_builder_style())
        // Lesson 4
        .nest("/stack", stack_router())
        // Lesson 5
        .nest("/layer", layer_router())
        .nest("/route-layer", route_layer_router())
        // Lesson 6
        .route("/as-service/{n}", get(as_service))
}

async fn dashboard() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "module": "10 Tower fundamentals",
        "lessons": [
            "GET /raw-service              Lesson 1: hand-written Service (route_service)",
            "GET /logged/hello             Lesson 2: hand-written LogLayer (see console + x-log-label)",
            "GET /order/router             Lesson 3: Router::layer A,B,C  => enters C > B > A",
            "GET /order/builder            Lesson 3: ServiceBuilder A,B,C => enters A > B > C",
            "GET /stack/slow/{ms}          Lesson 4: timeout 300ms, concurrency 2, load shed",
            "GET /layer/hit|missing        Lesson 5: .layer stamps hit AND missing",
            "GET /route-layer/hit|missing  Lesson 5: .route_layer stamps ONLY hit",
            "GET /as-service/{n}           Lesson 6: a Router called with oneshot"
        ]
    }))
}

// START OF LESSON 1
#[derive(Clone)]
struct EchoPathService;

impl Service<Request> for EchoPathService {
    type Response = Response;
    type Error = Infallible;
    type Future = Ready<Result<Response, Infallible>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: Request) -> Self::Future {
        let body = format!("EchoPathService saw path '{}'", request.uri().path());
        ready(Ok((StatusCode::OK, body).into_response()))
    }
}
// END OF LESSON 1

// START OF LESSON 2
#[derive(Clone)]
struct LogLayer {
    label: &'static str,
}

impl<S> Layer<S> for LogLayer {
    type Service = LogService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        LogService {
            inner,
            label: self.label,
        }
    }
}

#[derive(Clone)]
struct LogService<S> {
    inner: S,
    label: &'static str,
}

impl<S> Service<Request> for LogService<S>
where
    S: Service<Request, Response = Response> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request) -> Self::Future {
        let clone = self.inner.clone();
        let mut inner = std::mem::replace(&mut self.inner, clone);
        let label = self.label;
        let method = request.method().clone();
        let path = request.uri().path().to_string();
        let started = Instant::now();

        Box::pin(async move {
            let mut response = inner.call(request).await?;
            println!(
                "[{label}] {method} {path} -> {} in {:?}",
                response.status(),
                started.elapsed()
            );
            response
                .headers_mut()
                .insert("x-log-label", HeaderValue::from_static(label));
            Ok(response)
        })
    }
}
// END OF LESSON 2

// START OF LESSON 3
#[derive(Clone, Default)]
struct EntryTrace(Vec<&'static str>);

#[derive(Clone)]
struct TagLayer(&'static str);

impl<S> Layer<S> for TagLayer {
    type Service = TagService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        TagService { inner, tag: self.0 }
    }
}

#[derive(Clone)]
struct TagService<S> {
    inner: S,
    tag: &'static str,
}

impl<S> Service<Request> for TagService<S>
where
    S: Service<Request, Response = Response> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut request: Request) -> Self::Future {
        let clone = self.inner.clone();
        let mut inner = std::mem::replace(&mut self.inner, clone);
        let tag = self.tag;

        let mut trace = request
            .extensions_mut()
            .remove::<EntryTrace>()
            .unwrap_or_default();
        trace.0.push(tag);
        request.extensions_mut().insert(trace);

        Box::pin(async move {
            let mut response = inner.call(request).await?;
            let exit = match response
                .headers()
                .get("x-exit-order")
                .and_then(|v| v.to_str().ok())
            {
                Some(previous) => format!("{previous} -> {tag}"),
                None => tag.to_string(),
            };
            if let Ok(value) = HeaderValue::from_str(&exit) {
                response.headers_mut().insert("x-exit-order", value);
            }
            Ok(response)
        })
    }
}

async fn show_entry_order(request: Request) -> String {
    let trace = request
        .extensions()
        .get::<EntryTrace>()
        .cloned()
        .unwrap_or_default();
    format!(
        "request entered: {}\n(the response header x-exit-order shows the way out)\n",
        trace.0.join(" > ")
    )
}

fn order_router_style() -> Router {
    Router::new()
        .route("/", get(show_entry_order))
        .layer(TagLayer("A"))
        .layer(TagLayer("B"))
        .layer(TagLayer("C"))
}

fn order_builder_style() -> Router {
    Router::new().route("/", get(show_entry_order)).layer(
        ServiceBuilder::new()
            .layer(TagLayer("A"))
            .layer(TagLayer("B"))
            .layer(TagLayer("C")),
    )
}
// END OF LESSON 3

// START OF LESSON 4
async fn slow(Path(ms): Path<u64>) -> String {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    format!("finished after {ms} ms\n")
}

async fn handle_stack_error(error: BoxError) -> (StatusCode, String) {
    if error.is::<tower::timeout::error::Elapsed>() {
        (
            StatusCode::GATEWAY_TIMEOUT,
            "timed out: tower::timeout\n".to_string(),
        )
    } else if error.is::<tower::load_shed::error::Overloaded>() {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "shed: too many request in flight(tower::load_hed)\n".to_string(),
        )
    } else {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("unhandled service error: {error}"),
        )
    }
}

fn stack_router() -> Router {
    Router::new().route("/slow/{ms}", get(slow)).layer(
        ServiceBuilder::new()
            .layer(HandleErrorLayer::new(handle_stack_error))
            .load_shed()
            .layer(GlobalConcurrencyLimitLayer::new(2))
            .timeout(Duration::from_millis(300)),
    )
}
// END OF LESSON 4

// START OF LESSON 5
fn stamp() -> tower::util::MapResponseLayer<fn(Response) -> Response> {
    fn add_stamp(mut response: Response) -> Response {
        response
            .headers_mut()
            .insert("x-stamped", HeaderValue::from_static("yes"));
        response
    }
    tower::util::MapResponseLayer::new(add_stamp as fn(Response) -> Response)
}

async fn scoped_hit() -> &'static str {
    "a matched route\n"
}

async fn scoped_fallback() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "this routet's fallback\n")
}

fn layer_router() -> Router {
    Router::new()
        .route("/hit", get(scoped_hit))
        .fallback(scoped_fallback)
        .layer(stamp())
}

fn route_layer_router() -> Router {
    Router::new()
        .route("/hit", get(scoped_hit))
        .route_layer(stamp())
        .fallback(scoped_fallback)
}
// END OF LESSON 5

// START OF LESSON 6
fn inner_app() -> Router {
    Router::new().route(
        "/doubled/{n}",
        get(
            |Path(n): Path<u64>| async move { Json(serde_json::json!({"n": n, "doubled": n * 2})) },
        ),
    )
}

async fn as_service(Path(n): Path<u64>) -> Response {
    let request = match Request::builder()
        .uri(format!("/doubled/{n}"))
        .body(Body::empty())
    {
        Ok(request) => request,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    match inner_app().oneshot(request).await {
        Ok(response) => response,
        Err(never) => match never {},
    }
}
// END OF LESSON 6

// TESTS
#[cfg(test)]
mod tests {
    use super::*;

    async fn get_path(path: &str) -> Response {
        build_app()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    async fn text(response: Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn router_layer_last_added_is_outermost() {
        let response = get_path("/order/router").await;
        assert_eq!(response.headers()["x-exit-order"], "A -> B -> C")
    }

    #[tokio::test]
    async fn service_builder_first_listed_is_outermost() {
        let response = get_path("/order/builder").await;
        assert_eq!(response.headers()["x-exit-order"], "C -> B -> A");
    }

    #[tokio::test]
    async fn hand_written_layer_stamps_response() {
        let response = get_path("/logged/hello").await;
        assert_eq!(response.headers()["x-log-label"], "log-layer")
    }

    #[tokio::test]
    async fn hand_written_service_answer() {
        let response = get_path("/raw-service").await;
        assert!(text(response).await.contains("/raw-service"));
    }

    #[tokio::test]
    async fn timeout_become_504() {
        let response = get_path("/stack/slow/1000").await;
        assert_eq!(response.status(), StatusCode::GATEWAY_TIMEOUT);
        let response = get_path("/stack/slow/10").await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn load_shed_reject_request_beyond_the_currency_limit() {
        let app = build_app();
        let mut tasks = Vec::new();
        for _ in 0..6 {
            let app = app.clone();
            tasks.push(tokio::spawn(async move {
                let request = Request::get("/stack/slow/90").body(Body::empty()).unwrap();
                app.oneshot(request).await.unwrap().status()
            }));
        }

        let mut statuses = Vec::new();
        for task in tasks {
            statuses.push(task.await.unwrap());
        }

        let ok = statuses.iter().filter(|s| **s == StatusCode::OK).count();
        let err = statuses
            .iter()
            .filter(|s| **s == StatusCode::SERVICE_UNAVAILABLE)
            .count();
        assert_eq!(ok, 2);
        assert_eq!(err, 4);
    }

    #[tokio::main]
    async fn route_layer_skips_the_fallback_but_layer_does_not() {
        assert!(
            get_path("/layer/hit")
                .await
                .headers()
                .contains_key("x-stamped")
        );
        assert!(
            get_path("/layer/missing")
                .await
                .headers()
                .contains_key("x-stamped")
        );
        assert!(
            get_path("/route-layer/hit")
                .await
                .headers()
                .contains_key("x-stamped")
        );
        let miss = get_path("/route-layer/missing").await;
        assert_eq!(miss.status(), StatusCode::NOT_FOUND);
        assert!(!miss.headers().contains_key("x-stamped"));
    }

    #[tokio::test]
    async fn router_is_a_service() {
        let response = get_path("/as-service/21").await;
        assert!(text(response).await.contains("\"doubled\":42"));
    }
}
