use crate::handlers;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;

/// Admin API server
pub struct AdminServer {
    bind_addr: String,
    bind_port: u16,
}

impl AdminServer {
    pub fn new(bind_addr: String, bind_port: u16) -> Self {
        Self {
            bind_addr,
            bind_port,
        }
    }

    pub async fn start(&self) -> std::io::Result<()> {
        let addr = format!("{}:{}", self.bind_addr, self.bind_port)
            .parse::<std::net::SocketAddr>()?;

        let tcp_listener = TcpListener::bind(&addr).await?;
        info!("Admin API server started on {}", addr);

        loop {
            let (socket, _peer_addr) = tcp_listener.accept().await?;

            tokio::spawn(async move {
                let service = service_fn(|req: Request<hyper::body::Incoming>| {
                    route_request(req)
                });

                if let Err(e) = http1::Builder::new()
                    .serve_connection(socket, service)
                    .await
                {
                    eprintln!("Error serving admin connection: {}", e);
                }
            });
        }
    }
}

async fn route_request(
    req: Request<hyper::body::Incoming>,
) -> Result<Response<hyper::body::Body>, hyper::Error> {
    let path = req.uri().path();
    let method = req.method().to_string();

    let response = match (method.as_str(), path) {
        ("GET", "/api/v1/health") => handlers::health::handle_health().await,
        ("GET", "/api/v1/metrics") => handlers::metrics::handle_metrics().await,
        ("GET", "/api/v1/modules") => handlers::modules::handle_list_modules().await,
        ("POST", "/api/v1/modules/load") => handlers::modules::handle_load_module(req).await,
        ("DELETE", path) if path.starts_with("/api/v1/modules/") => {
            let module_name = &path["/api/v1/modules/".len()..];
            handlers::modules::handle_unload_module(module_name).await
        }
        ("GET", "/api/v1/config") => handlers::config::handle_get_config().await,
        ("POST", "/api/v1/config/validate") => handlers::config::handle_validate_config(req).await,
        _ => handlers::not_found().await,
    };

    Ok(response)
}
