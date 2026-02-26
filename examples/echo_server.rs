//! Simple echo server for testing
//!
//! This example runs a basic HTTP server that echoes back request information.
//! Use multiple instances with different ports for testing load balancing.
//!
//! Usage:
//!   cargo run --example echo_server -- 3001
//!   cargo run --example echo_server -- 3002
//!   # In another terminal:
//!   cargo run --example simple_proxy
//!   curl http://localhost:8080/api/users

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use std::env;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let port: u16 = env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(3001);

    let addr: SocketAddr = format!("127.0.0.1:{}", port).parse()?;

    let listener = TcpListener::bind(&addr).await?;
    info!("Echo server listening on {}", addr);

    loop {
        let (socket, peer_addr) = listener.accept().await?;

        tokio::spawn(async move {
            let service = service_fn(move |req: Request<hyper::body::Incoming>| {
                handle_echo_request(req, peer_addr)
            });

            if let Err(e) = http1::Builder::new()
                .serve_connection(socket, service)
                .await
            {
                eprintln!("Error: {}", e);
            }
        });
    }
}

async fn handle_echo_request(
    req: Request<hyper::body::Incoming>,
    peer_addr: SocketAddr,
) -> Result<Response<hyper::body::Body>, hyper::Error> {
    let method = req.method().to_string();
    let path = req.uri().path().to_string();

    let response_text = format!(
        r#"{{
  "method": "{}",
  "path": "{}",
  "from": "{}",
  "headers": {{
    "user-agent": "{}",
    "x-trace-id": "{}"
  }}
}}"#,
        method,
        path,
        peer_addr,
        req.headers()
            .get("user-agent")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown"),
        req.headers()
            .get("x-trace-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("none")
    );

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "application/json")
        .body(hyper::body::Body::from(response_text))
        .unwrap())
}
