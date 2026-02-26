use hyper::{Response, StatusCode};
use serde_json::json;

pub async fn handle_metrics() -> Response<hyper::body::Body> {
    let metrics = json!({
        "http_requests_total": 1_234_567,
        "http_request_latency_p50_ms": 5,
        "http_request_latency_p95_ms": 25,
        "http_request_latency_p99_ms": 75,
        "active_connections": 1024,
        "backend_healthy": 15,
        "backend_unhealthy": 0,
        "rate_limit_hits": 42
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(hyper::body::Body::from(metrics.to_string()))
        .unwrap()
}
