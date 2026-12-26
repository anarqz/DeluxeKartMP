# The DeluxeKartMP server (`server host`), built from this checkout (with npln/: git submodule update --init).
# Used by compose.yaml at the repo root.

# Rust 1.89 or newer: docker build --pull fetches the newest
FROM rust:1-bookworm AS build
WORKDIR /src
COPY rust/ rust/
COPY npln/rust/ npln/rust/
RUN --mount=type=cache,id=deluxekartmp-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=deluxekartmp-cargo-target,target=/src/rust/target \
    cargo build --release --locked --manifest-path rust/Cargo.toml -p deluxekartmp-server \
 && cp rust/target/release/server /usr/local/bin/server

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home-dir /data deluxekartmp \
 && install -d -o deluxekartmp -g deluxekartmp /data
COPY --from=build /usr/local/bin/server /usr/local/bin/server
USER deluxekartmp
WORKDIR /data
VOLUME /data
# First start creates keys, certificate, config, registry and vr.db in /data; settings come from DELUXEKARTMP_*.
ENV DELUXEKARTMP_DATA=/data
CMD ["server", "host"]
