---
status: superseded by ADR-0004
---

# Both crates come from git until the adapter is published

`codicefiscale` 0.1.0 is on crates.io but `laravel-codicefiscale` is not, and the adapter depends on the core by workspace path. Taking the core from crates.io and the adapter from git would put two distinct `codicefiscale` crates in the build, whose types don't unify. So both come from the `robertogallea/laravel-codicefiscale-rs` git repository, pinned by `Cargo.lock`. The showcase is the adapter's first real consumer, so the adapter is published only after the showcase has exercised its API; then both switch to crates.io versions together.
