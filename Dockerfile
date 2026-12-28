FROM rust:1-alpine AS build

RUN apk add --no-cache ca-certificates upx

WORKDIR /app

COPY . .

RUN cargo build --release --locked

RUN upx --best --lzma /app/target/release/tasks-manager

FROM scratch

COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/

COPY --from=build /app/target/release/tasks-manager /usr/local/bin/tasks-manager

USER 65534:65534

ENV HOST=0.0.0.0
EXPOSE 8080

CMD ["tasks-manager"]
