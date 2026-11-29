FROM rust:1.96-bookworm AS build

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo test --release --locked && cargo build --release --locked

FROM debian:bookworm-slim AS production

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/target/release/fxtwitter-discordbot /usr/local/bin/fxtwitter-discordbot
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/fxtwitter-discordbot"]
