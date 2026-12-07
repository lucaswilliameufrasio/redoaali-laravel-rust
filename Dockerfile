# syntax=docker/dockerfile:1

FROM node:26-bookworm-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.js tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

FROM rust:1.100-bookworm AS backend
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY resources ./resources
RUN cargo build --release --locked --target-dir /app/target

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tini \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend /app/target/release/redoaali-laravel-rust /app/redoaali-laravel-rust
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
COPY database/migrations ./database/migrations
RUN mkdir -p storage/logs storage/app \
    && useradd --system --uid 10001 --create-home app \
    && chown -R app:app /app
USER app
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    APP_ENV=production \
    APP_DEBUG=false
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1
ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["./redoaali-laravel-rust"]
