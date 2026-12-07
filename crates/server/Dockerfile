# Server image for linux/arm64 (the staging VM is an ARM64 machine).
# Build from the repository root:
#   docker build --platform linux/arm64 -f crates/server/Dockerfile .
#
# rust-toolchain.toml is left out of the build context (see .dockerignore), so
# the build uses the toolchain of this image instead of downloading another
# one with the wasm target.

# Base images are pinned by digest (the multi-platform index), so a rebuild
# uses exactly the same images until someone updates the digest on purpose.
# To update: `docker buildx imagetools inspect <tag>` and copy its Digest.

# rust:1.100-slim-trixie
FROM rust@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
# Book ch. 14 (release profiles): `--release` builds with optimizations.
# No `--features`: the image never contains the `dev-login` route (ADR 023).
# The cache mounts keep downloaded crates and compiled dependencies between
# local builds; they are not part of the image.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p lambdaria-server \
    && cp target/release/lambdaria-server /usr/local/bin/lambdaria-server

# Same Debian release as the build image, so the binary finds the same glibc.
# debian:trixie-slim
FROM debian@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin lambdaria
COPY --from=build /usr/local/bin/lambdaria-server /usr/local/bin/lambdaria-server
# The lesson content (public, like this image), read by `lambdaria-server
# import --content /content`, which the deploy runs before it restarts the
# server. The private quiz is never in the image: the VM mounts its own
# clone at /quiz for the import (docs/deploy.md "The quiz").
COPY content /content
USER lambdaria
ENV LAMBDARIA_BIND=0.0.0.0:8080
EXPOSE 8080
# The server handles SIGTERM itself (graceful shutdown), so it can be PID 1.
ENTRYPOINT ["/usr/local/bin/lambdaria-server"]
