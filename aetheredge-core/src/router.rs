use crate::types::*;
use crate::errors::{AetherEdgeError, Result};
use parking_lot::RwLock;
use std::sync::Arc;
use regex::Regex;

/// Route matcher and selector
pub struct Router {
    routes: Arc<RwLock<Vec<Route>>>,
    regex_cache: Arc<RwLock<std::collections::HashMap<String, Regex>>>,
}

impl Router {
    pub fn new() -> Self {
        Self {
            routes: Arc::new(RwLock::new(Vec::new())),
            regex_cache: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    pub fn add_route(&self, route: Route) -> Result<()> {
        let mut routes = self.routes.write();
        routes.push(route);
        routes.sort_by(|a, b| b.priority.cmp(&a.priority));
        Ok(())
    }

    pub fn match_route(&self, request: &HttpRequest) -> Result<Route> {
        let routes = self.routes.read();

        for route in routes.iter() {
            if self.matches_all(&route.matchers, request)? {
                return Ok(route.clone());
            }
        }

        Err(AetherEdgeError::RoutingError(
            "No matching route found".to_string(),
        ))
    }

    fn matches_all(&self, matchers: &[Matcher], request: &HttpRequest) -> Result<bool> {
        for matcher in matchers {
            if !self.matches_matcher(matcher, request)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn matches_matcher(&self, matcher: &Matcher, request: &HttpRequest) -> Result<bool> {
        match matcher {
            Matcher::Host { pattern } => {
                let host = request.get_header("host").map(|h| h.as_str()).unwrap_or("");
                Ok(self.matches_pattern(host, pattern))
            }

            Matcher::Path {
                pattern,
                match_type,
            } => {
                match match_type {
                    PathMatchType::Exact => Ok(request.path == *pattern),
                    PathMatchType::Prefix => Ok(request.path.starts_with(pattern)),
                    PathMatchType::Regex => {
                        // Convert path parameter pattern like "/users/:id" to regex "/users/[^/]+"
                        let regex_pattern = self.convert_path_to_regex(pattern);
                        self.matches_regex(&request.path, &regex_pattern)
                    }
                }
            }

            Matcher::Method { methods } => Ok(methods.contains(&request.method)),

            Matcher::Header { key, pattern } => {
                let header_value = request.get_header(key).map(|h| h.as_str()).unwrap_or("");
                Ok(self.matches_pattern(header_value, pattern))
            }

            Matcher::Query { key, pattern } => {
                let query = request.query.as_ref().map(|q| q.as_str()).unwrap_or("");
                let query_value = self.extract_query_param(query, key);
                Ok(self.matches_pattern(&query_value, pattern))
            }
        }
    }

    fn matches_pattern(&self, value: &str, pattern: &str) -> bool {
        if pattern == "*" {
            return true;
        }

        if pattern.ends_with("*") {
            let prefix = &pattern[..pattern.len() - 1];
            return value.starts_with(prefix);
        }

        if pattern.starts_with("*.") {
            let suffix = &pattern[1..];
            return value.ends_with(suffix);
        }

        value == pattern
    }

    fn matches_regex(&self, value: &str, pattern: &str) -> Result<bool> {
        let mut cache = self.regex_cache.write();

        if !cache.contains_key(pattern) {
            let regex = Regex::new(pattern)
                .map_err(|e| AetherEdgeError::RoutingError(format!("Invalid regex: {}", e)))?;
            cache.insert(pattern.to_string(), regex);
        }

        let regex = cache.get(pattern).unwrap();
        Ok(regex.is_match(value))
    }

    fn extract_query_param(&self, query: &str, key: &str) -> String {
        for param in query.split('&') {
            if let Some((k, v)) = param.split_once('=') {
                if k == key {
                    return v.to_string();
                }
            }
        }
        String::new()
    }

    fn convert_path_to_regex(&self, pattern: &str) -> String {
        let mut regex_pattern = pattern.to_string();
        // Replace :param with regex for path segments [^/]+
        regex_pattern = regex_pattern.replace(":id", "[0-9]+");
        regex_pattern = regex_pattern.replace(":slug", "[a-z0-9-]+");
        regex_pattern = regex_pattern.replace(":", "[^/]+");
        // Add anchors
        format!("^{}$", regex_pattern)
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_matching() {
        let router = Router::new();
        let route = Route {
            name: "test".to_string(),
            matchers: vec![Matcher::Path {
                pattern: "/api/*".to_string(),
                match_type: PathMatchType::Prefix,
            }],
            cluster: "api-cluster".to_string(),
            policies: vec![],
            transformations: vec![],
            priority: 100,
        };

        router.add_route(route).unwrap();

        let req = HttpRequest::new(
            HttpMethod::Get,
            "/api/users".to_string(),
            "127.0.0.1:8080".parse().unwrap(),
        );

        assert!(router.match_route(&req).is_ok());
    }
}
