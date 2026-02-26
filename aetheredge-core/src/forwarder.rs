use crate::types::*;
use crate::errors::Result;
use hyper::Client;
use hyper::{Body, Request, Response};
use std::time::Instant;
use tracing::{debug, error};

/// Forwards requests to backend servers
pub struct Forwarder;

impl Forwarder {
    pub async fn forward_request(
        backend: &Backend,
        request: &HttpRequest,
    ) -> Result<(Response<Body>, u128)> {
        let start = Instant::now();
        let client = Client::new();

        let backend_url = format!(
            "http://{}{}",
            backend.addr,
            request.full_path()
        );

        debug!("Forwarding {} {} to {}", request.method_str(), request.path, backend_url);

        let mut hyper_req = Request::builder()
            .method(request.method.to_hyper())
            .uri(backend_url.parse()?);

        // Add original headers
        for (key, value) in &request.headers {
            // Skip hop-by-hop headers
            if !Self::is_hop_by_hop_header(key) {
                hyper_req = hyper_req.header(key, value);
            }
        }

        // Add trace ID and forwarding headers
        hyper_req = hyper_req.header("X-Trace-ID", &request.trace_id);
        hyper_req = hyper_req.header("X-Forwarded-For", request.remote_addr.to_string());
        hyper_req = hyper_req.header("X-Forwarded-Proto", "http");

        let body = if let Some(body_bytes) = &request.body {
            Body::from(body_bytes.clone())
        } else {
            Body::empty()
        };

        let hyper_req = hyper_req.body(body)?;

        let timeout_duration = std::time::Duration::from_secs(30);
        let response = match tokio::time::timeout(
            timeout_duration,
            client.request(hyper_req)
        ).await {
            Ok(Ok(resp)) => resp,
            Ok(Err(e)) => {
                error!("Error forwarding to {}: {}", backend.addr, e);
                return Err(crate::errors::AetherEdgeError::ForwardingError(
                    format!("Failed to reach backend: {}", e)
                ));
            }
            Err(_) => {
                error!("Timeout forwarding to {}", backend.addr);
                return Err(crate::errors::AetherEdgeError::ForwardingError(
                    "Backend request timeout".to_string()
                ));
            }
        };

        let elapsed = start.elapsed().as_millis();
        debug!(
            "Backend response: status={}, latency={}ms",
            response.status(),
            elapsed
        );

        Ok((response, elapsed))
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
