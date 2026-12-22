# The web app (`serve`) with the recipes, for a server at home.
# Built and published by .github/workflows/release.yml on every release;
# docker-compose.yml runs it.

FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY fonts fonts
COPY src src
RUN cargo build --release --features web

FROM debian:bookworm-slim
# tzdata: dates and the season month in the local time zone (TZ).
RUN apt-get update \
    && apt-get install -y --no-install-recommends tzdata \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/cookbook /usr/local/bin/kookboek
COPY recepten /app/recepten
WORKDIR /app
ENV TZ=Europe/Amsterdam
# The shopping lists (lijsten.json).
VOLUME /data
EXPOSE 8080
CMD ["kookboek", "--recipes", "/app/recepten", "serve", "--address", "0.0.0.0:8080", "--data", "/data"]
