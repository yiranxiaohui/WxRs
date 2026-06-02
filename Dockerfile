# syntax=docker/dockerfile:1.7

# ----------------------------- web build -----------------------------
FROM oven/bun:1 AS web
WORKDIR /web

COPY web/package.json web/bun.lock ./
RUN bun install --frozen-lockfile

COPY web/ ./
RUN bun run build

# ----------------------------- server build --------------------------
FROM rust:1-bookworm AS server
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY migration ./migration
COPY src ./src

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked --bin wxrs \
 && cp target/release/wxrs /usr/local/bin/wxrs

# ----------------------------- runtime -------------------------------
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates tini \
 && rm -rf /var/lib/apt/lists/* \
 && useradd -r -u 10001 -m -d /app wxrs \
 && mkdir -p /app/data \
 && chown -R wxrs:wxrs /app

WORKDIR /app
USER wxrs

COPY --from=server --chown=wxrs:wxrs /usr/local/bin/wxrs /usr/local/bin/wxrs
COPY --from=web    --chown=wxrs:wxrs /web/dist ./web/dist

ENV BIND_ADDR=0.0.0.0:3000 \
    DATABASE_URL=sqlite:///app/data/wxrs.db?mode=rwc \
    RUST_LOG=wxrs=info,tower_http=info

EXPOSE 3000
VOLUME ["/app/data"]

ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["wxrs"]
