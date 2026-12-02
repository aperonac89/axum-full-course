use axum::{
    body::Body,
    extract::Path,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};

pub async fn download(Path(filename): Path<String>) -> Response {
    let file_bytes = "These are the course notes for module 06.
        Responses are code too: into_response() for the body,
        into_response_parts() for the decorations.\n";

    let safe_filename: String = filename
        .chars()
        .filter(|c| c.is_ascii_alphabetic() || *c == '.' || *c == '-')
        .collect();

    let disposition = format!("attachment: filename=\"{safe_filename}\"");
    let ok_disposition: Result<HeaderValue, _> = disposition.parse();

    match ok_disposition {
        Ok(value) => (
            StatusCode::OK,
            [
                (header::CONTENT_DISPOSITION, value),
                (
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("application/octect-stream"),
                ),
            ],
            file_bytes,
        )
            .into_response(),
        Err(_) => (StatusCode::OK, Body::from(file_bytes)).into_response(),
    }
}
