use axum::{
    http::{HeaderName, HeaderValue, header},
    response::AppendHeaders,
};

pub async fn etched_cookies() -> (AppendHeaders<[(HeaderName, HeaderValue); 1]>, &'static str) {
    (
        AppendHeaders([(
            header::SET_COOKIE,
            HeaderValue::from_static("visitor=yes; Path=/; Max-Age=86400; HttpOnly"),
        )]),
        "handed you a cookie named 'visitor'. curl -si shows Set-Cookie;\n\
        your browser would store it; curl saves to a jar file with -c.\n",
    )
}
