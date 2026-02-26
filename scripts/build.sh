#!/bin/bash

set -e

echo "🔨 Building AetherEdge..."

cargo build --release --all

echo "🔨 Building examples..."
cargo build --release --examples

echo ""
echo "✅ Build complete!"
echo ""
echo "📍 Binary locations:"
echo "   - Main binary: ./target/release/aetheredge"
echo "   - Core lib:    ./target/release/libaetheredge_core.rlib"
echo ""
echo "📍 Examples:"
echo "   - Simple proxy:       ./target/release/examples/simple_proxy"
echo "   - Echo server:        ./target/release/examples/echo_server"
echo "   - Advanced routing:   ./target/release/examples/advanced_routing"
echo ""
echo "🚀 Quick start:"
echo "   cargo run --example echo_server -- 3001    # Terminal 1"
echo "   cargo run --example echo_server -- 3002    # Terminal 2"
echo "   cargo run --example simple_proxy            # Terminal 3"
echo "   curl http://localhost:8080/api/users       # Terminal 4"
