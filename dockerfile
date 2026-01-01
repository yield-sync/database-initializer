# Build stage
FROM rust:1.75 AS builder

WORKDIR /app

COPY . .

RUN cargo build --release

# Runtime stage (small image)
FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /app/target/release/database-initializer .

RUN ./database-initializer
