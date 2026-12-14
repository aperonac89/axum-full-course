use axum::{
    Router,
    extract::Request,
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

use tower::{Layer, Service, ServiceBuilder};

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
    //             // Lesson 4
    //             .nest("/stack", stack_router())
    //             // Lesson 5
    //             .nest("/layer", layer_router())
    //             .nest("/route-layer", route_layer_router())
    //             // Lesson 6
    //             .route("/as-service/{n}", get(as_service))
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
