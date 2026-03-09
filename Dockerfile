# Multi-stage build for LightningMD
FROM rust:1.94-slim as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Create app directory
WORKDIR /app

# Copy dependency manifests
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src
COPY benches ./benches

# Build the application
RUN cargo build --release --bin lmd

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -s /bin/false lightningmd

# Copy the binary from builder stage
COPY --from=builder /app/target/release/lmd /usr/local/bin/lmd

# Create directories for input/output
RUN mkdir -p /data && chown lightningmd:lightningmd /data

# Switch to non-root user
USER lightningmd

# Set working directory
WORKDIR /data

# Default command
ENTRYPOINT ["/usr/local/bin/lmd"]
CMD ["--help"]

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD /usr/local/bin/lmd --version || exit 1

# Labels
LABEL org.opencontainers.image.title="LightningMD"
LABEL org.opencontainers.image.description="Ultra-fast Markdown to HTML converter"
LABEL org.opencontainers.image.vendor="LightningMD Team"
LABEL org.opencontainers.image.licenses="MIT OR Apache-2.0"
LABEL org.opencontainers.image.source="https://github.com/lightning-md/lightning-md"