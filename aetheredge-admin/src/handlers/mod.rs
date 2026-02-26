pub mod health;
pub mod metrics;
pub mod modules;
pub mod config;

use hyper::{Response, StatusCode};

pub async fn not_found() -> Response<hyper::body::Body> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(hyper::body::Body::from(r#"{"error": "Endpoint not found"}"#))
        .unwrap()
}
