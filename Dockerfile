# --- Builder stage ---
FROM rust:1.81-alpine AS builder

# Install required build dependencies
RUN apk update && apk add --no-cache \
    pkgconfig \
    openssl-dev \
    build-base \
    ca-certificates \
    perl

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
FROM rust:1.81-alpine

# Install OpenSSL (required by Actix)
RUN apk add --no-cache \
    libssl3 \
    openssl \
    ca-certificates

# Create a non-root user
RUN adduser -D appuser
    
# Copy the compiled binary from the builder
COPY --from=builder /app/target/release/the_cloud_collective /usr/local/bin/the_cloud_collective

COPY --from=builder /app/frontend /frontend
COPY --from=builder /app/src /src


# IMPORTANT: Copy the required shared libraries
# COPY --from=builder /usr/lib/libssl.so* /usr/lib/
# COPY --from=builder /usr/lib/libcrypto.so* /usr/lib/

# Set permissions
RUN chown appuser:appuser /usr/local/bin/the_cloud_collective
    
# Use non-root user to run the binary
USER appuser
    
# Expose the port used by actix-web
EXPOSE 50005
    
# Start the application
CMD ["the_cloud_collective"]
