use crate::types::*;
use crate::router::Router;
use crate::loadbalancer::LoadBalancer;
use crate::errors::Result;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode, Body};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{info, error, debug};
use bytes::Bytes;

/// HTTP listener for incoming connections
pub struct Listener {
    config: ListenerConfig,
}

impl Listener {
    pub fn new(config: ListenerConfig) -> Self {
        Self { config }
    }

    pub async fn start(
        &self,
        router: Arc<Router>,
        load_balancers: Arc<std::collections::HashMap<String, Arc<LoadBalancer>>>,
    ) -> Result<()> {
        let addr = format!("{}:{}", self.config.bind_addr, self.config.bind_port)
            .parse::<std::net::SocketAddr>()?;

        let tcp_listener = TcpListener::bind(&addr).await?;
        info!(
            "Listener {} started on {} (TLS: {})",
            self.config.name, addr, self.config.use_tls
        );

        loop {
            let (socket, peer_addr) = tcp_listener.accept().await?;

            let router = Arc::clone(&router);
            let load_balancers = Arc::clone(&load_balancers);

            tokio::spawn(async move {
                let service = service_fn(move |req: Request<hyper::body::Incoming>| {
                    let router = Arc::clone(&router);
                    let load_balancers = Arc::clone(&load_balancers);

                    handle_request(req, peer_addr, router, load_balancers)
                });

                if let Err(e) = http1::Builder::new()
                    .serve_connection(socket, service)
                    .await
                {
                    error!("Error serving connection from {}: {}", peer_addr, e);
                }
            });
        }
    }

    fn is_hop_by_hop_header(header: &str) -> bool {
        matches!(
            header.to_lowercase().as_str(),
            "connection"
                | "keep-alive"
                | "proxy-authenticate"
                | "proxy-authorization"
                | "te"
                | "trailers"
                | "transfer-encoding"
                | "upgrade"
        )
    }
}

async fn handle_request(
    req: Request<hyper::body::Incoming>,
    peer_addr: std::net::SocketAddr,
    router: Arc<Router>,
    load_balancers: Arc<std::collections::HashMap<String, Arc<LoadBalancer>>>,
) -> Result<Response<Body>> {
    let start_time = std::time::Instant::now();
    
    let method = HttpMethod::from_hyper(req.method());
    let path = req.uri().path().to_string();
    let query = req.uri().query().map(|q| q.to_string());

    let mut aetheredge_req = HttpRequest::new(method, path, peer_addr);
    aetheredge_req.query = query;

    // Copy headers
    for (key, value) in req.headers() {
        if let Ok(val_str) = value.to_str() {
            aetheredge_req.add_header(
                key.to_string().to_lowercase(),
                val_str.to_string(),
            );
        }
    }

    // Collect request body
    let (parts, body) = req.into_parts();
    let body_bytes = match hyper::body::to_bytes(body).await {
        Ok(b) => b,
        Err(e) => {
            error!("Failed to collect request body: {}", e);
            return Ok(Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .body(Body::from("Invalid request body"))
                .unwrap());
        }
    };
    
    if !body_bytes.is_empty() {
        aetheredge_req.body = Some(body_bytes);
    }

    debug!(
        "Incoming request: {} {} from {} (trace_id: {})",
        aetheredge_req.method_str(),
        aetheredge_req.path,
        peer_addr,
        aetheredge_req.trace_id
    );

    // Match route
    let route = match router.match_route(&aetheredge_req) {
        Ok(r) => r,
        Err(e) => {
            error!("No matching route for {} {}: {}", aetheredge_req.method_str(), aetheredge_req.path, e);
            return Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .header("X-Trace-ID", &aetheredge_req.trace_id)
                .body(Body::from("Route not found"))
                .unwrap());
        }
    };

    // Select backend
    let lb = match load_balancers.get(&route.cluster) {
        Some(lb) => lb,
        None => {
            error!("Cluster '{}' not configured", route.cluster);
            return Ok(Response::builder()
                .status(StatusCode::SERVICE_UNAVAILABLE)
                .header("X-Trace-ID", &aetheredge_req.trace_id)
                .body(Body::from("Cluster not configured"))
                .unwrap());
        }
    };

    let backend = match lb.select_backend(&aetheredge_req) {
        Ok(b) => b,
        Err(e) => {
            error!("No healthy backends available: {}", e);
            return Ok(Response::builder()
                .status(StatusCode::SERVICE_UNAVAILABLE)
                .header("X-Trace-ID", &aetheredge_req.trace_id)
                .body(Body::from("No healthy backends"))
                .unwrap());
        }
    };

    match crate::forwarder::Forwarder::forward_request(&backend, &aetheredge_req).await {
        Ok((backend_response, backend_latency)) => {
            let total_elapsed = start_time.elapsed().as_millis();
            
            info!(
                "Request completed: {} {} -> {} in {}ms (backend: {}ms, route: {}, backend: {})",
                aetheredge_req.method_str(),
                aetheredge_req.path,
                backend_response.status(),
                total_elapsed,
                backend_latency,
                route.name,
                backend.id
            );

            // Collect response body
            let status = backend_response.status();
            let headers = backend_response.headers().clone();
            let body = match hyper::body::to_bytes(backend_response.into_body()).await {
                Ok(b) => b,
                Err(e) => {
                    error!("Failed to collect backend response: {}", e);
                    return Ok(Response::builder()
                        .status(StatusCode::BAD_GATEWAY)
                        .header("X-Trace-ID", &aetheredge_req.trace_id)
                        .body(Body::from("Failed to read backend response"))
                        .unwrap());
                }
            };

            // Build response
            let mut response_builder = Response::builder()
                .status(status)
                .header("X-Trace-ID", &aetheredge_req.trace_id)
                .header("X-AetherEdge", "true")
                .header("X-Route", &route.name)
                .header("X-Backend", &backend.id)
                .header("X-Response-Time", format!("{}ms", total_elapsed));

            // Copy backend response headers
            for (key, value) in headers.iter() {
                if !Listener::is_hop_by_hop_header(key.as_str()) {
                    if let Ok(val_str) = value.to_str() {
                        response_builder = response_builder.header(key, val_str);
                    }
                }
            }

            Ok(response_builder
                .body(Body::from(body))
                .unwrap())
        }
        Err(e) => {
            error!("Failed to forward request: {}", e);
            Ok(Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .header("X-Trace-ID", &aetheredge_req.trace_id)
                .body(Body::from("Backend communication error"))
                .unwrap())
        }
    }
}
