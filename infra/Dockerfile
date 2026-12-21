# syntax=docker/dockerfile:1
# Build from the repository root: docker build -f infra/Dockerfile -t yaker .

ARG RUST_IMAGE=rust:1-slim-bookworm
ARG RUNTIME_IMAGE=gcr.io/distroless/cc-debian12:nonroot
FROM ${RUST_IMAGE} AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src/engine src/engine
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p yaker \
    && cp target/release/yaker /usr/local/bin/yaker \
    && mkdir -p /data

FROM ${RUNTIME_IMAGE}
COPY --from=build /usr/local/bin/yaker /usr/local/bin/yaker
# The withdrawal journal lives here. Keep it on storage that database backups do not overwrite.
COPY --from=build --chown=nonroot:nonroot /data /var/lib/yaker
ENV YAKER_BIND=0.0.0.0:8080 \
    YAKER_WITHDRAWAL_JOURNAL=/var/lib/yaker/withdrawals.jsonl
VOLUME ["/var/lib/yaker"]
EXPOSE 8080
USER nonroot
ENTRYPOINT ["/usr/local/bin/yaker"]
