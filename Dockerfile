# Multi-stage build for minimal production image
FROM rust:1.75 as builder

WORKDIR /usr/src/ml_inference

# Copy dependency files first for better layer caching
COPY Cargo.toml ./
COPY src ./src
COPY tests ./tests
COPY examples ./examples

# Build the application in release mode
RUN cargo build --release

# Production stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy the binary from builder
COPY --from=builder /usr/src/ml_inference/target/release/ml_inference /usr/local/bin/ml_inference

# Expose the port
EXPOSE 3000

# Set environment variables
ENV RUST_LOG=info
ENV HOST=0.0.0.0
ENV PORT=3000

# Run the binary
CMD ["ml_inference"]

