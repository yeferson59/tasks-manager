FROM rust:1-alpine AS build

WORKDIR /app

COPY . .

RUN cargo build --release --locked

FROM scratch

COPY --from=build /app/target/release/tasks-manager /usr/local/bin/tasks-manager

USER 65534:65534

ENV HOST=0.0.0.0
EXPOSE 8080

CMD ["tasks-manager"]
