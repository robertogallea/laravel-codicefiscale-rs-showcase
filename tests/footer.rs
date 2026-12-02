use codicefiscale::{BirthPlaceDataset, DatasetHeader};
use laravel::Application;
use laravel::testing::prelude::*;

fn without_dataset() -> Application {
    app::testing::builder()
        .with_env("CODICEFISCALE_DATASET_PATH", "/nonexistent/places.json")
        .create()
}

fn with_sources(dates: &[(&str, &str)]) -> (tempfile::TempDir, Application) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("places.json");
    let header = DatasetHeader {
        sources: dates
            .iter()
            .map(|(name, date)| ((*name).to_owned(), date.parse().unwrap()))
            .collect(),
        php_parity_version: "3.3.0".to_owned(),
    };
    BirthPlaceDataset::new(header, []).save(&path).unwrap();

    let app = app::testing::builder()
        .with_env(
            "CODICEFISCALE_DATASET_PATH",
            path.to_string_lossy().into_owned(),
        )
        .create();
    (dir, app)
}

#[laravel::test]
async fn the_footer_shows_the_fixture_datasets_freshness_date_in_english(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Birthplace data as of 15 Jan 2026");
}

#[laravel::test]
async fn the_footer_writes_the_date_in_the_active_locales_format(app: Application) {
    let switched = app.get("/locale/it").await;

    app.get("/")
        .with_cookies_from(&switched)
        .await
        .assert_see("Dati sui luoghi di nascita aggiornati al 15 gen 2026");
}

#[laravel::test(app = without_dataset)]
async fn the_footer_is_absent_when_no_dataset_is_loaded(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_dont_see("Birthplace data as of");

    let switched = app.get("/locale/it").await;
    app.get("/")
        .with_cookies_from(&switched)
        .await
        .assert_dont_see("Dati sui luoghi di nascita");
}

#[laravel::test]
async fn the_footer_date_is_the_most_recent_source_date_of_the_header() {
    let (_dir, app) = with_sources(&[
        ("anpr_comuni", "2025-12-31"),
        ("istat_suppressed_comuni", "2026-03-09"),
        ("maeci_stati_esteri", "2026-02-01"),
    ]);

    app.get("/")
        .await
        .assert_see("Birthplace data as of 9 Mar 2026");
}
