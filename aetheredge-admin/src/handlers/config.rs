use hyper::{Request, Response, StatusCode};
use serde_json::json;

pub async fn handle_get_config() -> Response<hyper::body::Body> {
    let config = json!({
        "version": "1.0",
        "listeners": [
            {
                "name": "https",
                "bind": "0.0.0.0",
                "port": 443
            }
        ],
        "clusters": 3,
        "routes": 5
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(hyper::body::Body::from(config.to_string()))
        .unwrap()
}

pub async fn handle_validate_config(
    _req: Request<hyper::body::Incoming>,
) -> Response<hyper::body::Body> {
    let response = json!({
        "valid": true,
        "errors": [],
        "warnings": []
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(hyper::body::Body::from(response.to_string()))
        .unwrap()
}
