use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use bytes::Bytes;

/// HTTP request method
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
    Options,
    Connect,
    Trace,
}

impl HttpMethod {
    pub fn from_hyper(method: &http::Method) -> Self {
        match method {
            &http::Method::GET => Self::Get,
            &http::Method::POST => Self::Post,
            &http::Method::PUT => Self::Put,
            &http::Method::DELETE => Self::Delete,
            &http::Method::PATCH => Self::Patch,
            &http::Method::HEAD => Self::Head,
            &http::Method::OPTIONS => Self::Options,
            &http::Method::CONNECT => Self::Connect,
            &http::Method::TRACE => Self::Trace,
            _ => Self::Get,
        }
    }

    pub fn to_hyper(self) -> http::Method {
        match self {
            Self::Get => http::Method::GET,
            Self::Post => http::Method::POST,
            Self::Put => http::Method::PUT,
            Self::Delete => http::Method::DELETE,
            Self::Patch => http::Method::PATCH,
            Self::Head => http::Method::HEAD,
            Self::Options => http::Method::OPTIONS,
            Self::Connect => http::Method::CONNECT,
            Self::Trace => http::Method::TRACE,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Patch => "PATCH",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
            Self::Connect => "CONNECT",
            Self::Trace => "TRACE",
        }
    }
}

/// HTTP request representation
#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
    pub query: Option<String>,
    pub headers: HashMap<String, String>,
    pub body: Option<Bytes>,
    pub remote_addr: SocketAddr,
    pub trace_id: String,
    pub timestamp: std::time::Instant,
}

impl HttpRequest {
    pub fn new(
        method: HttpMethod,
        path: String,
        remote_addr: SocketAddr,
    ) -> Self {
        Self {
            method,
            path,
            query: None,
            headers: HashMap::new(),
            body: None,
            remote_addr,
            trace_id: uuid::Uuid::new_v4().to_string(),
            timestamp: std::time::Instant::now(),
        }
    }

    pub fn add_header(&mut self, key: String, value: String) {
        self.headers.insert(key, value);
    }

    pub fn get_header(&self, key: &str) -> Option<&String> {
        self.headers.get(key)
    }

    pub fn method_str(&self) -> &'static str {
        self.method.as_str()
    }

    pub fn full_path(&self) -> String {
        if let Some(query) = &self.query {
            format!("{}?{}", self.path, query)
        } else {
            self.path.clone()
        }
    }

    pub fn is_method(&self, method: HttpMethod) -> bool {
        self.method == method
    }

    pub fn elapsed_ms(&self) -> u128 {
        self.timestamp.elapsed().as_millis()
    }
}

/// HTTP response representation
#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Option<Bytes>,
    pub latency_ms: u64,
}

impl HttpResponse {
    pub fn new(status: u16) -> Self {
        Self {
            status,
            headers: HashMap::new(),
            body: None,
            latency_ms: 0,
        }
    }

    pub fn add_header(&mut self, key: String, value: String) {
        self.headers.insert(key, value);
    }

    pub fn with_body(mut self, body: Bytes) -> Self {
        self.body = Some(body);
        self
    }
}

/// Backend representation (upstream server)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backend {
    pub id: String,
    pub addr: SocketAddr,
    pub weight: u32,
    pub status: BackendStatus,
    pub active_connections: u32,
    pub total_requests: u64,
    pub total_errors: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendStatus {
    Healthy,
    Unhealthy,
    Draining,
}

/// Load balancing strategy
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadBalancingStrategy {
    RoundRobin,
    LeastConnections,
    Random,
    Weighted,
    IpHash,
}

/// Cluster of backends
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cluster {
    pub name: String,
    pub backends: Vec<Backend>,
    pub lb_strategy: LoadBalancingStrategy,
    pub health_check_interval_secs: u64,
    pub health_check_timeout_secs: u64,
    pub health_check_path: String,
}

/// Route matcher types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config", rename_all = "snake_case")]
pub enum Matcher {
    Host {
        pattern: String,
    },
    Path {
        pattern: String,
        match_type: PathMatchType,
    },
    Method {
        methods: Vec<HttpMethod>,
    },
    Header {
        key: String,
        pattern: String,
    },
    Query {
        key: String,
        pattern: String,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PathMatchType {
    Exact,
    Prefix,
    Regex,
}

/// Route configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    pub name: String,
    pub matchers: Vec<Matcher>,
    pub cluster: String,
    pub policies: Vec<String>,
    pub transformations: Vec<String>,
    pub priority: u32,
}

/// Configuration for listener
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListenerConfig {
    pub name: String,
    pub bind_addr: String,
    pub bind_port: u16,
    pub use_tls: bool,
    pub tls_cert_path: Option<String>,
    pub tls_key_path: Option<String>,
}
