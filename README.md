# AetherEdge - High-Performance Rust Reverse Proxy

A next-generation reverse proxy written in Rust with:
- Blazing fast async I/O (Tokio)
- Flexible routing (host, path, method, headers, regex)
- Multiple load balancing strategies
- Built-in security (JWT, rate limiting, mTLS)
- WASM-based extensibility
- First-class observability (Prometheus, OpenTelemetry)
- Hot configuration reloading

## Quick Start

### Using Docker Compose

\`\`\`bash
docker-compose up
\`\`\`

This starts:
- AetherEdge on ports 80/443 (HTTP/HTTPS)
- Admin API on port 9001
- Metrics on port 9090
- Mock backend services

### Building from Source

\`\`\`bash
# Build release binary
cargo build --release

# Run with configuration
AETHEREDGE_CONFIG=config.yaml ./target/release/aetheredge
\`\`\`

### Configuration

Edit `config.yaml` to:
- Define listeners (HTTP/HTTPS)
- Add routes with matchers
- Configure backends and clusters
- Set up load balancing strategies
- Configure security policies

## Architecture

\`\`\`
Internet Request
    ↓
┌─────────────────────┐
│ AetherEdge Listener │
│ (TLS Termination)   │
└──────────┬──────────┘
           ↓
┌─────────────────────┐
│ Route Matching      │
│ (Priority-based)    │
└──────────┬──────────┘
           ↓
┌─────────────────────┐
│ Security Policies   │
│ (JWT, Rate Limit)   │
└──────────┬──────────┘
           ↓
┌─────────────────────┐
│ Load Balancer       │
│ (Select Backend)    │
└──────────┬──────────┘
           ↓
┌─────────────────────┐
│ Backend Connection  │
│ (Connection Pool)   │
└──────────┬──────────┘
           ↓
     Backend Server
\`\`\`

## API Endpoints

### Admin API (Port 9001)

- `GET /api/v1/health` - Health check
- `GET /api/v1/metrics` - Prometheus metrics
- `GET /api/v1/modules` - List WASM modules
- `POST /api/v1/modules/load` - Load WASM module
- `DELETE /api/v1/modules/{name}` - Unload WASM module
- `GET /api/v1/config` - Get current config
- `POST /api/v1/config/validate` - Validate config

## Performance

- Single node: 100k-1M req/s
- Latency p50: 1-5ms
- Latency p99: 15-50ms
- Memory: ~50-100MB base + ~10KB per connection

## Security

- TLS 1.2+ with strong cipher suites
- JWT validation with signature verification
- Rate limiting (token bucket algorithm)
- mTLS support for backend connections
- WAF-style IP blacklisting
- WASM sandboxing with memory/CPU limits

## Extending with WASM

Create a Rust project targeting WASM:

```rust
#[no_mangle]
pub extern "C" fn on_request() -> i32 {
    // Your custom logic here
    0
}
