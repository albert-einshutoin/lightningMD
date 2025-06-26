# LightningMD Benchmark Environment
# Standardized environment for consistent benchmarking across systems

FROM ubuntu:22.04

# Set environment variables
ENV DEBIAN_FRONTEND=noninteractive
ENV RUST_VERSION=1.75.0
ENV NODE_VERSION=20.11.0
ENV HYPERFINE_VERSION=1.18.0

# Install system dependencies
RUN apt-get update && apt-get install -y \
    curl \
    wget \
    git \
    build-essential \
    pkg-config \
    libssl-dev \
    python3 \
    python3-pip \
    jq \
    bc \
    time \
    htop \
    psmisc \
    && rm -rf /var/lib/apt/lists/*

# Install Node.js
RUN curl -fsSL https://deb.nodesource.com/setup_20.x | bash - \
    && apt-get install -y nodejs

# Install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y \
    && . ~/.cargo/env \
    && rustup default ${RUST_VERSION} \
    && rustup component add clippy rustfmt

# Add Rust to PATH
ENV PATH="/root/.cargo/bin:${PATH}"

# Install hyperfine for benchmarking
RUN wget https://github.com/sharkdp/hyperfine/releases/download/v${HYPERFINE_VERSION}/hyperfine_${HYPERFINE_VERSION}_amd64.deb \
    && dpkg -i hyperfine_${HYPERFINE_VERSION}_amd64.deb \
    && rm hyperfine_${HYPERFINE_VERSION}_amd64.deb

# Install competitor Rust parsers
RUN . ~/.cargo/env \
    && cargo install pulldown-cmark --features=simd \
    && cargo install comrak --features=simd

# Install Pandoc
RUN wget https://github.com/jgm/pandoc/releases/download/3.1.9/pandoc-3.1.9-1-amd64.deb \
    && dpkg -i pandoc-3.1.9-1-amd64.deb \
    && rm pandoc-3.1.9-1-amd64.deb

# Install cmark-gfm
RUN git clone https://github.com/github/cmark-gfm.git /tmp/cmark-gfm \
    && cd /tmp/cmark-gfm \
    && make \
    && make install \
    && ldconfig \
    && rm -rf /tmp/cmark-gfm

# Create benchmark user (non-root for security)
RUN useradd -m -s /bin/bash benchmark \
    && usermod -aG sudo benchmark

# Set up working directory
WORKDIR /benchmarks

# Copy benchmark suite
COPY . /benchmarks/

# Change ownership to benchmark user
RUN chown -R benchmark:benchmark /benchmarks

# Switch to benchmark user
USER benchmark

# Install Node.js dependencies
RUN cd /benchmarks && npm install

# Install additional Node.js dependencies for monitoring
RUN npm install -g node-cron nodemailer node-fetch

# Build LightningMD
RUN cd /benchmarks/.. \
    && . ~/.cargo/env \
    && cargo build --release --features=simd

# Set environment variables for optimal performance
ENV RUSTFLAGS="-C target-cpu=native"
ENV NODE_OPTIONS="--max-old-space-size=4096"

# Create directories for results
RUN mkdir -p /benchmarks/results \
    && mkdir -p /benchmarks/monitoring/data

# Expose port for monitoring dashboard (if implemented)
EXPOSE 3000

# Default command
CMD ["bash"]

# Labels for metadata
LABEL maintainer="LightningMD Team <lightningmd@example.com>"
LABEL description="Standardized benchmarking environment for LightningMD"
LABEL version="1.0"
LABEL environment="benchmark"