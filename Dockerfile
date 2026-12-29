FROM rust:1-alpine AS build

RUN apk add --no-cache ca-certificates upx

WORKDIR /app

# Compile only the dependencies, with an empty main, so this layer stays cached
# until Cargo.toml or Cargo.lock change
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && \
    cargo build --release --locked && \
    rm -rf src

COPY migrations ./migrations
COPY src ./src

# touch: the copied main.rs is older than the empty one, so cargo would skip it
RUN touch src/main.rs && cargo build --release --locked

RUN upx --best --lzma target/release/tasks-manager

FROM oven/bun:alpine AS frontend

WORKDIR /frontend

COPY frontend/package.json frontend/bun.lock ./

RUN bun install --frozen-lockfile

COPY frontend/ .

RUN bun run build

FROM scratch

COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/

COPY --from=build /app/target/release/tasks-manager /usr/local/bin/tasks-manager

WORKDIR /usr/local/share/tasks-manager

COPY --from=frontend /frontend/dist ./frontend/dist

USER 65534:65534

ENV HOST=0.0.0.0
EXPOSE 8080

CMD ["tasks-manager"]
