use axum::{
    extract::Path,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, IntoResponseParts, Response, ResponseParts},
};

enum CacheControl {
    NoStore,
    Public { max_age: u32 },
    Private { max_age: u32 },
}

impl IntoResponseParts for CacheControl {
    type Error = std::convert::Infallible;

    fn into_response_parts(self, mut res: ResponseParts) -> Result<ResponseParts, Self::Error> {
        let text = match self {
            CacheControl::NoStore => "no-store".to_string(),
            CacheControl::Public { max_age } => format!("public, max-age={max_age}"),
            CacheControl::Private { max_age } => format!("private, max-age={max_age}"),
        };

        let value =
            HeaderValue::from_str(&text).unwrap_or_else(|_| HeaderValue::from_static("no-store"));
        res.headers_mut().insert(header::CACHE_CONTROL, value);
        Ok(res)
    }
}

pub async fn cache_demo(Path(mode): Path<String>) -> Response {
    let cache = match mode.as_str() {
        "public" => CacheControl::Public { max_age: 3600 },
        "private" => CacheControl::Private { max_age: 60 },
        _ => CacheControl::NoStore,
    };

    (cache, format!("cache mode: {mode}\n")).into_response()
}

pub struct LinkHeader(String);
pub struct InvalidHeader(String);

impl IntoResponse for InvalidHeader {
    fn into_response(self) -> Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("invalid header value: {}", self.0),
        )
            .into_response()
    }
}

impl IntoResponseParts for LinkHeader {
    type Error = InvalidHeader;

    fn into_response_parts(self, mut res: ResponseParts) -> Result<ResponseParts, Self::Error> {
        let value =
            HeaderValue::from_str(&self.0).map_err(|_| InvalidHeader(format!("{:?}\n", self.0)))?;
        res.headers_mut().insert(header::LINK, value);
        Ok(res)
    }
}

pub async fn fallible_part(Path(value): Path<String>) -> (LinkHeader, &'static str) {
    (LinkHeader(value), "the link header was accepted\n")
}
