#!/bin/bash

set -e

echo "🧪 Running tests..."

cargo test --all -- --test-threads=1 --nocapture

echo ""
echo "🧪 Running doc tests..."
cargo test --doc

echo ""
echo "✅ All tests passed!"
echo ""
echo "💡 Tip: Use RUST_LOG=aetheredge=debug for detailed logging"
