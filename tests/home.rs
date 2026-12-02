use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_shows_the_demonstration_card_in_english_by_default(app: Application) {
    let year = laravel::now().year();

    let edition = format!("Ed. {year}");

    app.get("/")
        .await
        .assert_ok()
        .assert_see("Demonstration card")
        .assert_see(&edition)
        .assert_see("Codice Fiscale Studio · Rust")
        .assert_see("A showcase of every laravel-codicefiscale feature, in Rust.");
}

#[laravel::test]
async fn the_home_page_lists_the_nine_features_in_order_with_their_quadro_codes(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Explore every feature")
        .assert_see_in_order(&[
            "CF·1",
            "Calculate",
            "CF·2",
            "Decode",
            "CF·3",
            "Person matching",
            "OM",
            "Omocodia playground",
            "RS",
            "Repository-swap demo",
            "BD",
            "Birth-year resolution playground",
            "BH",
            "Birthplace history",
            "VR",
            "The plain validation rule",
            "PD",
            "People directory",
        ])
        .assert_see("Generate a codice fiscale from a name, birth date, gender, and birthplace.")
        .assert_see("A real model with a CodiceFiscaleColumn, seeded, listed, and creatable.");
}

#[laravel::test]
async fn every_feature_entry_links_to_its_page(app: Application) {
    let response = app.get("/").await;
    response.assert_ok();

    for href in [
        r#"href="/""#,
        r#"href="/?mode=decode""#,
        r#"href="/?mode=decode&amp;match=1""#,
        r#"href="/explore/omocodia""#,
        r#"href="/explore/repositories""#,
        r#"href="/explore/birth-date-resolver""#,
        r#"href="/explore/birthplace-history""#,
        r#"href="/explore/validation-rule""#,
        r#"href="/people""#,
    ] {
        response.assert_see_html(href);
    }
}
