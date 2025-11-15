# Rust GPUI Application Dockerfile
# Note: GPUI requires platform-specific dependencies

FROM rust:1.75 as builder

# Install system dependencies for GPUI
RUN apt-get update && apt-get install -y \
    libxcb-shape0-dev \
    libxcb-xfixes0-dev \
    libxkbcommon-dev \
    libssl-dev \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy manifests
COPY Cargo.toml ./

# Copy source code
COPY src ./src

# Build the application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    libxcb-shape0 \
    libxcb-xfixes0 \
    libxkbcommon0 \
    libssl3 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/rust-gpui-app .

# Run the application
CMD ["./rust-gpui-app"]
