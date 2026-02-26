use hyper::{Request, Response, StatusCode};
use serde_json::json;

pub async fn handle_list_modules() -> Response<hyper::body::Body> {
    let modules = json!({
        "modules": [
            {
                "name": "custom-auth",
                "status": "loaded",
                "invocations": 1_234_567,
                "avg_duration_ms": 2.3,
                "errors": 0
            }
        ]
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(hyper::body::Body::from(modules.to_string()))
        .unwrap()
}

pub async fn handle_load_module(
    _req: Request<hyper::body::Incoming>,
) -> Response<hyper::body::Body> {
    let response = json!({
        "status": "loaded",
        "module": "my-module",
        "message": "Module loaded successfully"
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(hyper::body::Body::from(response.to_string()))
        .unwrap()
}

pub async fn handle_unload_module(module_name: &str) -> Response<hyper::body::Body> {
    let response = json!({
        "status": "unloaded",
        "module": module_name,
        "message": "Module unloaded successfully"
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(hyper::body::Body::from(response.to_string()))
        .unwrap()
}
