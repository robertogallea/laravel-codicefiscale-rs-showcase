mod support;

use app::models::Person;
use app::seeders;
use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_production_seeder_creates_the_three_profiles(app: Application) {
    app.seed(seeders::people).await;

    app.assert_database_count("people", 3).await;
    for (first, last, code) in [
        ("Mario", "Rossi", "RSSMRA85D12F205O"),
        ("Giulia", "Bianchi", "BNCGLI90P63F839R"),
        ("Luca", "Verdi", "VRDLCU78T01L219R"),
    ] {
        app.assert_database_has(
            "people",
            json!({ "first_name": first, "last_name": last, "codice_fiscale": code }),
        )
        .await;
    }
}

#[laravel::test]
async fn running_the_production_seeder_twice_leaves_exactly_three(
    _app: Application,
) -> laravel::Result<()> {
    seeders::demo_profiles().await?;
    seeders::demo_profiles().await?;

    assert_eq!(Person::query().count().await?, 3);
    Ok(())
}

#[laravel::test]
async fn the_development_seeder_adds_twenty_people(app: Application) {
    app.seed(seeders::dev_people).await;

    app.assert_database_count("people", 20).await;
}
