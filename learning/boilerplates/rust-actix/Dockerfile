FROM rust:1.75-alpine AS builder
RUN apk add --no-cache musl-dev postgresql-dev
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src
COPY src ./src
RUN cargo build --release

FROM alpine:latest
RUN apk add --no-cache ca-certificates libpq
WORKDIR /app
COPY --from=builder /app/target/release/rust-actix /app/rust-actix
EXPOSE 8080
CMD ["./rust-actix"]
