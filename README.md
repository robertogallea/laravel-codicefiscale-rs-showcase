# Codice Fiscale Studio · Rust

A [Laravel for Rust](https://crates.io/crates/laravel-rust) showcase of the `codicefiscale` and `laravel-codicefiscale` crates ([`laravel-codicefiscale-rs`](https://github.com/robertogallea/laravel-codicefiscale-rs)). It is the twin of the PHP showcase, [`laravel-codicefiscale-showcase`](https://github.com/robertogallea/laravel-codicefiscale-showcase): same pages, same paths, English and Italian, each linking to the same page on the other. The spec is issue #1; `CONTEXT.md` and `docs/adr/` hold the glossary and decisions.

Server-rendered MiniJinja pages, HTMX for fragments, Alpine for client-only bits, Tailwind through its standalone CLI. No Node.

## Local setup

You need Rust 1.99 or newer.

```sh
# 1. The stylesheet (downloads the pinned Tailwind CLI into bin/, once).
scripts/build-css.sh            # add --watch while editing templates

# 2. An application key, written to .env.
cargo run -- key:generate

# 3. The birthplace dataset. Either download the real one (all of Italy and the
#    world, from the government sources) ...
cargo run -- codice-fiscale:update-places
#    ... or point the app at the small committed fixture dataset:
echo 'CODICEFISCALE_DATASET_PATH=tests/fixtures/places.json' >> .env

# 4. Serve on http://127.0.0.1:8000
cargo run
```

`.env.example` lists the settings. `/up` is the health check. Without a dataset the app still runs, every code fails with an unknown birthplace and the footer's freshness line is hidden.

HTMX and Alpine are vendored under `public/js` at pinned versions (HTMX 2.0.8, Alpine 3.15.2); `scripts/vendor-assets.sh` re-downloads them when a version is bumped. The fonts under `public/fonts` (Space Grotesk, Newsreader, IBM Plex Mono) come from the PHP showcase and are SIL OFL licensed.

## Tests

```sh
cargo test
```

Tests boot the whole app under `#[laravel::test]` and drive it over HTTP. They read `tests/fixtures/places.json`, a committed dataset in the core's versioned format, built from the PHP showcase's test repository (Milano with two eras, Roma, Napoli, Torino, Stati Uniti d'America, Nuova Nazione, Comune Storico, the three eras of G698 and no X999). Nothing is downloaded in tests or in CI.

To regenerate the fixture dataset after editing the records:

```sh
cargo run --example build_fixture_dataset
```

The output is deterministic, and CI fails if the committed file differs from it.

## CI

`.github/workflows/ci.yml` runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. The built stylesheet is not committed: the test job builds it with the pinned, checksum-verified Tailwind CLI to prove it still builds, and the container image will build it too. The two crates come from crates.io (ADR-0004), pinned by `Cargo.lock`; the `scripts` job runs `scripts/check-crates-io.sh` to keep it so.
