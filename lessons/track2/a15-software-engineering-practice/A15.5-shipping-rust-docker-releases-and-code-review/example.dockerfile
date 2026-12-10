# Stage 1: build with the full toolchain (about 1.5 GB, never shipped)
FROM rust:1.97-slim AS build
WORKDIR /app

# Build the dependencies first so this layer is cached until Cargo.toml or Cargo.lock change.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

COPY src ./src
RUN touch src/main.rs && cargo build --release

# Stage 2: copy only the binary into a small base image
FROM debian:bookworm-slim
RUN useradd --create-home app
USER app
COPY --from=build /app/target/release/shiftboard /usr/local/bin/shiftboard
ENV PORT=8000
EXPOSE 8000
CMD ["shiftboard"]