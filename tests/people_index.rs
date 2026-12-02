mod support;

use laravel::Application;
use laravel::testing::prelude::*;
use support::add_person;

/// Fifteen people whose last names sort as `Last01` to `Last15`, created in
/// reverse so the order is not the insertion order.
async fn fifteen() -> laravel::Result<()> {
    for n in (1..=15).rev() {
        add_person("Anna", &format!("Last{n:02}"), n).await?;
    }
    Ok(())
}

#[laravel::test]
async fn the_empty_directory_shows_its_empty_state(app: Application) {
    app.get("/people")
        .await
        .assert_ok()
        .assert_see("People directory")
        .assert_see("New person")
        .assert_see("No people yet — run the database seeder.")
        .assert_dont_see("Codice fiscale</th>");
}

#[laravel::test]
async fn the_index_lists_people_by_last_then_first_name(app: Application) -> laravel::Result<()> {
    add_person("Zoe", "Bianchi", 3).await?;
    add_person("Anna", "Rossi", 1).await?;
    add_person("Mario", "Rossi", 2).await?;

    app.get("/people")
        .await
        .assert_ok()
        .assert_see_in_order(&[
            "Name",
            "Codice fiscale",
            "Zoe Bianchi",
            "Anna Rossi",
            "Mario Rossi",
        ])
        .assert_dont_see("No people yet");
    Ok(())
}

#[laravel::test]
async fn the_index_shows_each_stored_code_and_links_to_the_person(
    app: Application,
) -> laravel::Result<()> {
    let person = support::store("Mario", "Rossi", "RSSMRA95E05F205Z").await?;

    app.get("/people")
        .await
        .assert_ok()
        .assert_see("RSSMRA95E05F205Z")
        .assert_see_html(&format!(r#"href="/people/{}""#, person.id));
    Ok(())
}

#[laravel::test]
async fn fifteen_people_make_pages_of_ten_and_five(app: Application) -> laravel::Result<()> {
    fifteen().await?;

    app.get("/people")
        .await
        .assert_ok()
        .assert_see("Last01")
        .assert_see("Last10")
        .assert_dont_see("Last11")
        .assert_see(r#"href="/people?page=2""#);

    app.get("/people?page=2")
        .await
        .assert_ok()
        .assert_see("Last11")
        .assert_see("Last15")
        .assert_dont_see("Last10")
        .assert_see(r#"href="/people?page=1""#);
    Ok(())
}

#[laravel::test]
async fn the_frame_shows_pd_and_nine_of_nine_and_next_wraps_to_calculate(app: Application) {
    app.get("/people")
        .await
        .assert_ok()
        .assert_see("Quadro PD")
        .assert_see("9 of 9")
        .assert_see_in_order(&["Next", "Calculate"])
        .assert_see_html(r#"href="/""#);
}

#[laravel::test]
async fn the_index_is_in_italian_after_switching(app: Application) {
    let switched = app.get("/locale/it").await;

    app.get("/people")
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("Rubrica delle persone")
        .assert_see("Nuova persona")
        .assert_see("Ancora nessuna persona")
        .assert_see("9 di 9");
}
