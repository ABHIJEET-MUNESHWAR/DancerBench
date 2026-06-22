# syntax=docker/dockerfile:1

# ---- Builder ----
FROM rust:1.89-slim-bookworm AS builder
WORKDIR /build
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release -p dancerbench-node

# ---- Runtime ----
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home dancerbench
COPY --from=builder /build/target/release/dancerbench /usr/local/bin/dancerbench
USER 10001
ENV DB_HOST=0.0.0.0 DB_PORT=8080 RUST_LOG=info
EXPOSE 8080
ENTRYPOINT ["dancerbench"]
CMD ["serve"]
