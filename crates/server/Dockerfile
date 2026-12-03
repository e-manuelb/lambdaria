# Server image for linux/arm64 (the staging VM is an ARM64 machine).
# Build from the repository root:
#   docker build --platform linux/arm64 -f crates/server/Dockerfile .
#
# rust-toolchain.toml is left out of the build context (see .dockerignore), so
# the build uses the toolchain of this image instead of downloading another
# one with the wasm target.

FROM rust:1.100-slim-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
# Book ch. 14 (release profiles): `--release` builds with optimizations.
# The cache mounts keep downloaded crates and compiled dependencies between
# local builds; they are not part of the image.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p lambdaria-server \
    && cp target/release/lambdaria-server /usr/local/bin/lambdaria-server

# Same Debian release as the build image, so the binary finds the same glibc.
FROM debian:trixie-slim
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin lambdaria
COPY --from=build /usr/local/bin/lambdaria-server /usr/local/bin/lambdaria-server
USER lambdaria
ENV LAMBDARIA_BIND=0.0.0.0:8080
EXPOSE 8080
# The server handles SIGTERM itself (graceful shutdown), so it can be PID 1.
ENTRYPOINT ["/usr/local/bin/lambdaria-server"]
