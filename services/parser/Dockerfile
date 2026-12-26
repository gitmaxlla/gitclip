FROM rust:1.100-slim-bookworm AS chef
WORKDIR /app

RUN cargo install cargo-chef --locked

FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json

RUN --mount=type=cache,target=/usr/local/cargo/registry \
  --mount=type=cache,target=/app/target \
  cargo chef cook --release --locked --recipe-path recipe.json

COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
  --mount=type=cache,target=/app/target \
  cargo build --release --locked && \
  cp /app/target/release/gitclip-gh-parser /app/gitclip-gh-parser

RUN mkdir -p /data && chown 65532:65532 /data

FROM gcr.io/distroless/static-debian12:nonroot AS prod
WORKDIR /app

COPY --from=builder --chown=65532:65532 /data /data
COPY --from=builder /app/gitclip-gh-parser /app/gitclip-gh-parser

CMD ["/app/gitclip-gh-parser"]

FROM chef AS dev
RUN cargo install cargo-watch --locked
CMD ["cargo", "watch", "-x", "run"]
