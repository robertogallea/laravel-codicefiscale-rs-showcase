---
status: accepted
---

# Both crates from crates.io

`codicefiscale` and `laravel-codicefiscale` 0.1.0 are both published, so the showcase takes them from crates.io (`version = "0.1"`) instead of the git `main` branch of ADR-0002, which this supersedes. They switch together: the adapter requires the core as a registry dependency, so mixing sources would again put two distinct `codicefiscale` crates in the build. The enabled features do not change (`model` on the adapter, `fake` through the app's `dev-seed` feature). `Cargo.lock` pins the exact releases with their checksums, and `scripts/check-crates-io.sh`, run by CI's `scripts` job, fails if either crate resolves from a git source again.
