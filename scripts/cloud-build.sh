#!/usr/bin/env bash
# Laravel Cloud build command: the three steps the Dockerfile does in stages.
# Set the environment's build command to: scripts/cloud-build.sh
set -euo pipefail

# 1. Stylesheet (gitignored, built with the Tailwind standalone CLI).
scripts/build-css.sh
test -s public/css/app.css

# 2. Binary.
cargo build --release --locked --bin codice-fiscale-studio

# 3. Birthplace dataset, from the release assets the PHP showcase mirrors.
#    The ISTAT report is paged over POST, so a local shim pages the mirror.
unset OTEL_EXPORTER_OTLP_TRACES_ENDPOINT OTEL_EXPORTER_OTLP_ENDPOINT
command -v python3 >/dev/null || { echo "cloud-build: python3 is required for the dataset shim" >&2; exit 1; }
ASSETS=https://github.com/robertogallea/laravel-codicefiscale-showcase/releases/download/anpr-sources
export CODICEFISCALE_SOURCE_MUNICIPALITIES="$ASSETS/ANPR_archivio_comuni.csv"
export CODICEFISCALE_SOURCE_SUPPRESSED_MUNICIPALITIES=http://127.0.0.1:8099/ISTAT_comuni_soppressi.json
export CODICEFISCALE_SOURCE_COUNTRIES="$ASSETS/tabella_2_statiesteri.xlsx"
export CODICEFISCALE_SOURCE_HISTORICAL_COUNTRIES="$ASSETS/ISTAT_storico_paesi_esteri.json"
export CODICEFISCALE_DATASET_PATH="$PWD/storage/codicefiscale/places.json"
mkdir -p storage/codicefiscale

python3 docker/istat-mirror-shim.py 8099 "$ASSETS" &
shim=$!
trap 'kill $shim 2>/dev/null || true' EXIT
for _ in $(seq 50); do
  python3 -c "import socket; socket.create_connection(('127.0.0.1', 8099), 1).close()" 2>/dev/null && break
  sleep 0.2
done
# Until 9 December 2026 Cloud compiled outside ./target, so the binary was not at
# ./target/release during the build. It is there now; cargo run works either way
# and reuses the release profile built in step 2.
cargo run --release --locked --bin codice-fiscale-studio -- codice-fiscale:update-places
test -s "$CODICEFISCALE_DATASET_PATH"
