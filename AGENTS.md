# AGENTS.md

Guidance for AI coding agents working in this repository.

## Project

`robertogallea/laravel-codicefiscale-rs-showcase` ("Codice Fiscale Studio · Rust") is a Laravel for Rust showcase of the `codicefiscale` and `laravel-codicefiscale` crates (`robertogallea/laravel-codicefiscale-rs`). It is the feature-parity twin of the PHP showcase `robertogallea/laravel-codicefiscale-showcase`: same pages, same paths, same story. The spec is issue #1.

## Conventions

- Rust edition 2024. Laravel for Rust is a beta: read its source in `~/.cargo/registry/src/*/laravel-rust-*/` rather than trusting memory.
- Frontend is MiniJinja + HTMX + Alpine, styled with the Tailwind standalone CLI; no Node toolchain (ADR-0001).
- Both crates come from crates.io (`version = "0.1"`, ADR-0004), pinned by `Cargo.lock`; `scripts/check-crates-io.sh` (tested by `scripts/test-check-crates-io.sh`) fails if either resolves from anywhere else.
- Tests go through the HTTP seam: boot the app under `#[laravel::test]` against the committed fixture dataset and drive it like a browser. Never download birthplace data in tests or CI, except the CI `image` job, whose image build downloads the real dataset by design (#3); its smoke run needs no network.
- The shell seams (`docker/entrypoint.sh`, `scripts/render-deploy.sh`) have their own tests, `scripts/test-entrypoint.sh` and `scripts/test-render-deploy.sh`, run by CI's `scripts` job against fakes. The deploy workflows (`.github/workflows/deploy.yml`, `refresh.yml`, both calling `publish-and-deploy.yml`) and `render.yaml` are described in `docs/deploy-render.md`; the weekly refresh is the only path besides the CI `image` job that downloads birthplace data.
- Before committing run `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.
- Read `CONTEXT.md` and the relevant `docs/adr/*.md` before making changes; use the glossary's terms exactly. See `docs/agents/domain.md`.
- Commit messages never mention authors: no `Co-Authored-By:` trailers or similar attribution lines.

## Agent skills

### Issue tracker

Issues live on GitHub (`robertogallea/laravel-codicefiscale-rs-showcase`), via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `CONTEXT.md` + `docs/adr/` at the repo root. See `docs/agents/domain.md`.
