use hyper::{Response, StatusCode};
use serde_json::json;

pub async fn handle_health() -> Response<hyper::body::Body> {
    let body = json!({
        "status": "healthy",
        "uptime_seconds": 0,
        "version": env!("CARGO_PKG_VERSION")
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(hyper::body::Body::from(body.to_string()))
        .unwrap()
}
