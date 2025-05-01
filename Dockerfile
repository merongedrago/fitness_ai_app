# --- Builder stage ---
FROM rust:1.81-slim AS builder

# Install required build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    build-essential \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

    # Create a new empty shell project
WORKDIR /app
    
    # Dependencies are copied separately to cache builds
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release && rm -r src
    
    # Now copy actual source code
COPY . .
    
    # Build the actual app
RUN cargo build --release

    # --- Runtime stage ---
FROM debian:bullseye-slim
    
    # Create a non-root user
RUN useradd -m appuser
    
    # Copy the compiled binary from the builder
COPY --from=builder /app/target/release/the_cloud_collective /usr/local/bin/the_cloud_collective
    
    # Set permissions
RUN chown appuser:appuser /usr/local/bin/the_cloud_collective
    
    # Use non-root user to run the binary
USER appuser
    
    # Expose the port used by actix-web
EXPOSE 8080
    
    # Start the application
CMD ["the_cloud_collective"]
    