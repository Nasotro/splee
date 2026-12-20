FROM rust:1.93 AS builder

WORKDIR /app

# Build dependencies first? Copy manifests + vendor + migrations + src (splee uses sqlx::migrate!()).
COPY Cargo.toml Cargo.lock ./
COPY vendor ./vendor
COPY migrations ./migrations
COPY src ./src

RUN cargo build --release --locked --bin splee

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/splee /usr/local/bin/splee

ENV RUST_LOG=info
EXPOSE 8787

CMD ["splee"]
