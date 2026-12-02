//! The application as the tests boot it: the same wiring as production, reading
//! the committed fixture dataset instead of a downloaded one.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Where the committed fixture dataset lives.
pub const FIXTURE_DATASET: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/places.json");

/// The production application, configured for tests and pointed at the fixture dataset.
/// Tests that need something different (no dataset, another locale) adjust it before `create`.
pub fn builder() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("CODICEFISCALE_DATASET_PATH", FIXTURE_DATASET)
        // Every test gets its own migrated in-memory database, rolled back at
        // the end (ADR-0003).
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .refresh_database()
}

/// The application `#[laravel::test]` boots by default.
pub fn create() -> Application {
    builder().create()
}
