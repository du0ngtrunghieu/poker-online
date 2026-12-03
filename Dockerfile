# Stage 1: Build React + Vite frontend
FROM node:22-alpine AS web-builder
WORKDIR /app/web
COPY web/package.json web/package-lock.json* ./
RUN npm ci --ignore-scripts
COPY web/ ./
RUN npm run build

# Stage 2: Build Rust microservices workspace
FROM rust:1-bookworm AS rust-builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY services ./services
RUN cargo build --release --workspace

# Stage 3: Minimal hardened non-root runtime image containing all 4 Rust microservices + SPA
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd -g 10001 poker \
    && useradd -u 10001 -g 10001 -m -s /usr/sbin/nologin poker \
    && mkdir -p /app/web/dist /data \
    && chown -R 10001:10001 /app /data

COPY --from=rust-builder /app/target/release/gateway-service /usr/local/bin/gateway-service
COPY --from=rust-builder /app/target/release/auth-service /usr/local/bin/auth-service
COPY --from=rust-builder /app/target/release/game-service /usr/local/bin/game-service
COPY --from=rust-builder /app/target/release/ai-service /usr/local/bin/ai-service
COPY --from=web-builder /app/web/dist /app/web/dist

RUN chmod 755 /usr/local/bin/*-service && chown -R 10001:10001 /app /data

USER 10001:10001
WORKDIR /app
EXPOSE 8080
CMD ["/usr/local/bin/gateway-service"]
