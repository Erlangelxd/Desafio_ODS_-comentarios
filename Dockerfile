FROM rust:1-slim-bookworm AS compilacion
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends build-essential pkg-config ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && printf 'fn main() {}' > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src
COPY src ./src
COPY public ./public
RUN touch src/main.rs && cargo build --release --locked

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home app
WORKDIR /app
COPY --from=compilacion --chown=app:app /app/target/release/desafio-ods-comentarios /usr/local/bin/desafio-ods-comentarios
COPY --from=compilacion --chown=app:app /app/public ./public
USER app
ENV PORT=10000
ENV COMMENTS_ENABLED=true
EXPOSE 10000
CMD ["/usr/local/bin/desafio-ods-comentarios"]
