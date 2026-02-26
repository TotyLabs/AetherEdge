//! Simple example: Run a basic reverse proxy
//!
//! This example creates a minimal AetherEdge instance that proxies requests
//! to a simple echo server.
//!
//! Usage:
//!   cargo run --example simple_proxy
//!   curl http://localhost:8080/api/users

use aetheredge_core::{
    Listener, ListenerConfig, Router, LoadBalancer, Cluster, Backend,
    BackendStatus, Route, Matcher, PathMatchType, HttpMethod,
    LoadBalancingStrategy,
};
use std::sync::Arc;
use std::collections::HashMap;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Create router
    let router = Arc::new(Router::new());

    // Create route: any request to /api/* goes to api-cluster
    let api_route = Route {
        name: "api-route".to_string(),
        matchers: vec![
            Matcher::Path {
                pattern: "/api/*".to_string(),
                match_type: PathMatchType::Prefix,
            },
        ],
        cluster: "api-cluster".to_string(),
        policies: vec![],
        transformations: vec![],
        priority: 100,
    };

    router.add_route(api_route)?;

    // Create cluster with backends
    let api_cluster = Cluster {
        name: "api-cluster".to_string(),
        backends: vec![
            Backend {
                id: "api-1".to_string(),
                addr: "127.0.0.1:3001".parse()?,
                weight: 50,
                status: BackendStatus::Healthy,
                active_connections: 0,
                total_requests: 0,
                total_errors: 0,
            },
            Backend {
                id: "api-2".to_string(),
                addr: "127.0.0.1:3002".parse()?,
                weight: 50,
                status: BackendStatus::Healthy,
                active_connections: 0,
                total_requests: 0,
                total_errors: 0,
            },
        ],
        lb_strategy: LoadBalancingStrategy::RoundRobin,
        health_check_interval_secs: 10,
        health_check_timeout_secs: 5,
        health_check_path: "/health".to_string(),
    };

    let lb = Arc::new(LoadBalancer::new(api_cluster));
    
    // Start health checks
    lb.clone().start_health_checks();

    let mut load_balancers = HashMap::new();
    load_balancers.insert("api-cluster".to_string(), lb);

    let load_balancers = Arc::new(load_balancers);

    // Create listener
    let listener_config = ListenerConfig {
        name: "http".to_string(),
        bind_addr: "127.0.0.1".to_string(),
        bind_port: 8080,
        use_tls: false,
        tls_cert_path: None,
        tls_key_path: None,
    };

    let listener = Listener::new(listener_config);

    info!("Starting AetherEdge proxy on http://127.0.0.1:8080");
    info!("Try: curl http://localhost:8080/api/users");

    listener.start(router, load_balancers).await?;

    Ok(())
}
