//! Advanced example: Multiple routes with different matchers
//!
//! This example shows how to use different types of matchers:
//! - Host matching
//! - Path prefix matching
//! - Method matching
//! - Header matching

use aetheredge_core::*;
use std::sync::Arc;
use std::collections::HashMap;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let router = Arc::new(Router::new());

    // Route 1: API requests
    router.add_route(Route {
        name: "api-route".to_string(),
        matchers: vec![
            Matcher::Path {
                pattern: "/api/*".to_string(),
                match_type: PathMatchType::Prefix,
            },
            Matcher::Method {
                methods: vec![HttpMethod::Get, HttpMethod::Post],
            },
        ],
        cluster: "api-cluster".to_string(),
        policies: vec![],
        transformations: vec![],
        priority: 100,
    })?;

    // Route 2: Static files (higher priority for exact matches)
    router.add_route(Route {
        name: "static-route".to_string(),
        matchers: vec![
            Matcher::Path {
                pattern: "/static/*".to_string(),
                match_type: PathMatchType::Prefix,
            },
        ],
        cluster: "static-cluster".to_string(),
        policies: vec![],
        transformations: vec![],
        priority: 50,
    })?;

    // Route 3: Health checks
    router.add_route(Route {
        name: "health-route".to_string(),
        matchers: vec![
            Matcher::Path {
                pattern: "/health".to_string(),
                match_type: PathMatchType::Exact,
            },
        ],
        cluster: "local-health".to_string(),
        policies: vec![],
        transformations: vec![],
        priority: 200,
    })?;

    // Setup clusters
    let api_cluster = Cluster {
        name: "api-cluster".to_string(),
        backends: vec![Backend {
            id: "api-1".to_string(),
            addr: "127.0.0.1:3001".parse()?,
            weight: 100,
            status: BackendStatus::Healthy,
            active_connections: 0,
            total_requests: 0,
            total_errors: 0,
        }],
        lb_strategy: LoadBalancingStrategy::RoundRobin,
        health_check_interval_secs: 10,
        health_check_timeout_secs: 5,
        health_check_path: "/health".to_string(),
    };

    let mut load_balancers = HashMap::new();
    load_balancers.insert("api-cluster".to_string(), Arc::new(LoadBalancer::new(api_cluster)));

    let listener_config = ListenerConfig {
        name: "http".to_string(),
        bind_addr: "127.0.0.1".to_string(),
        bind_port: 8080,
        use_tls: false,
        tls_cert_path: None,
        tls_key_path: None,
    };

    let listener = Listener::new(listener_config);

    info!("Advanced routing proxy started on http://127.0.0.1:8080");
    info!("Routes:");
    info!("  /api/*     -> api-cluster (GET, POST only)");
    info!("  /static/*  -> static-cluster");
    info!("  /health    -> local-health");

    listener.start(router, Arc::new(load_balancers)).await?;

    Ok(())
}
