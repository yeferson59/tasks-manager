FROM rust:1-alpine AS build

WORKDIR /app

COPY . .

RUN cargo build --release --locked

FROM scratch

COPY --from=build /app/target/release/hola /usr/local/bin/hola

USER nobody

ENV HOST=0.0.0.0
EXPOSE 8080

CMD ["tareas-api"]
