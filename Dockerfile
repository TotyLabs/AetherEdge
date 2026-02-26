# Build stage
FROM rust:latest as builder

WORKDIR /app

# Copy source code
COPY . .

# Build AetherEdge
RUN cargo build --release --bin aetheredge

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/aetheredge /usr/local/bin/aetheredge

# Copy default config
COPY config.yaml /etc/aetheredge/config.yaml

# Create non-root user
RUN useradd -m -u 1001 aetheredge && \
    chown -R aetheredge:aetheredge /app

USER aetheredge

# Expose ports
EXPOSE 80 443 9001 9090

# Set config path
ENV AETHEREDGE_CONFIG=/etc/aetheredge/config.yaml

ENTRYPOINT ["aetheredge"]
