FROM rust:1-alpine AS build

RUN apk add --no-cache ca-certificates upx

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
COPY src ./src

RUN --mount=type=cache,id=tasks-manager-cargo-registry,target=/usr/local/cargo/registry \
  --mount=type=cache,id=tasks-manager-target,target=/app/target,sharing=locked \
  touch src/main.rs && \
  cargo build --release --locked && \
  cp target/release/tasks-manager /tasks-manager

RUN upx --best --lzma /tasks-manager

FROM oven/bun:alpine AS frontend

WORKDIR /frontend

COPY frontend/package.json frontend/bun.lock ./

RUN --mount=type=cache,id=tasks-manager-bun,target=/root/.bun/install/cache \
  bun install --frozen-lockfile

COPY frontend/ .

RUN bun run build

FROM scratch

COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/

COPY --from=build /tasks-manager /usr/local/bin/tasks-manager

WORKDIR /usr/local/share/tasks-manager

COPY --from=frontend /frontend/dist ./frontend/dist

USER 65534:65534

ENV HOST=0.0.0.0
EXPOSE 8080

CMD ["tasks-manager"]
