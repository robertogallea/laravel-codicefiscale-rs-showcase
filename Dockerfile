# syntax=docker/dockerfile:1

# 1. Builder: the release binary and the stylesheet. The toolchain must be at
#    least the adapter's rust-version (1.99).
FROM rust:1.100-bookworm AS builder

WORKDIR /app

# build.rs and database/ (the People directory's migrations and seeders, which
# src/lib.rs includes by path) exist only once the directory does; the
# wildcards match nothing without it, so the infra stack builds alone too.
COPY Cargo.toml Cargo.lock build.rs* ./
COPY --parents database*/** ./
COPY src ./src
COPY resources ./resources
COPY public ./public
COPY scripts ./scripts
# The CLI is a pinned, checksum-verified download (no Node, ADR-0001). The
# examples and tests are not copied, so `--bin` is all that is built.
RUN scripts/build-css.sh \
    && test -s public/css/app.css \
    && cargo build --release --locked --bin codice-fiscale-studio


# 2. Dataset: the real birthplace dataset, built by the adapter's own command
#    from the PHP showcase's mirror of the ANPR, ISTAT and MAECI sources. ANPR's
#    WAF rejects Render's network, so no government endpoint is contacted, only
#    the GitHub release assets.
FROM debian:bookworm-slim AS dataset

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates python3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/codice-fiscale-studio /usr/local/bin/codice-fiscale-studio
COPY docker/istat-mirror-shim.py /usr/local/share/istat-mirror-shim.py

# The adapter downloads the ISTAT suppressed-comuni report as pages over POST,
# and the mirror holds it as one static file, so a local shim
# (docker/istat-mirror-shim.py) pages the mirrored file. The other three
# sources are plain GETs and point at the release assets directly.
ENV ASSETS=https://github.com/robertogallea/laravel-codicefiscale-showcase/releases/download/anpr-sources
ENV CODICEFISCALE_SOURCE_MUNICIPALITIES=${ASSETS}/ANPR_archivio_comuni.csv \
    CODICEFISCALE_SOURCE_SUPPRESSED_MUNICIPALITIES=http://127.0.0.1:8099/ISTAT_comuni_soppressi.json \
    CODICEFISCALE_SOURCE_COUNTRIES=${ASSETS}/tabella_2_statiesteri.xlsx \
    CODICEFISCALE_SOURCE_HISTORICAL_COUNTRIES=${ASSETS}/ISTAT_storico_paesi_esteri.json \
    CODICEFISCALE_DATASET_PATH=/app/storage/codicefiscale/places.json

# Changing this value invalidates the layer below, so the weekly refresh
# (`--build-arg DATASET_REFRESH=...`) downloads the sources again instead of
# reusing the cached dataset.
ARG DATASET_REFRESH=none
RUN mkdir -p /app/storage/codicefiscale \
    && echo "dataset refresh: ${DATASET_REFRESH}" \
    && (python3 /usr/local/share/istat-mirror-shim.py 8099 "$ASSETS" & echo $! > /tmp/shim.pid) \
    && for i in $(seq 50); do python3 -c "import socket; socket.create_connection(('127.0.0.1', 8099), 1).close()" 2>/dev/null && break; sleep 0.2; done \
    && codice-fiscale-studio codice-fiscale:update-places \
    && kill "$(cat /tmp/shim.pid)" \
    && test -s "$CODICEFISCALE_DATASET_PATH"


# 3. Runtime: the binary, resources/, public/ and the dataset.
FROM debian:bookworm-slim AS runtime

RUN useradd --system --create-home --home-dir /app --shell /usr/sbin/nologin app

WORKDIR /app

COPY --from=builder /app/target/release/codice-fiscale-studio /usr/local/bin/codice-fiscale-studio
COPY --from=builder --chown=app:app /app/resources ./resources
COPY --from=builder --chown=app:app /app/public ./public
COPY --from=dataset --chown=app:app /app/storage ./storage
COPY docker/entrypoint.sh /usr/local/bin/entrypoint
RUN chmod +x /usr/local/bin/entrypoint \
    && mkdir -p storage/framework storage/logs storage/app \
    && chown -R app:app storage

# APP_KEY is not baked in: the host provides it (Render generates it). The
# People directory's SQLite file lives in storage/app (created above, owned by
# the runtime user), with the two variables its .env.example sets. The
# container's disk is ephemeral, so the entrypoint migrates and seeds on every
# start. The variables are inert in a binary built without the database.
ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    PORT=10000 \
    DB_CONNECTION=sqlite \
    DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc \
    CODICEFISCALE_DATASET_PATH=/app/storage/codicefiscale/places.json

USER app

EXPOSE 10000

ENTRYPOINT ["entrypoint"]
