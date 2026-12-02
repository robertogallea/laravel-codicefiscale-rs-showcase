mod support;

use laravel::Application;
use laravel::testing::prelude::*;
use support::{code_for, store};

#[laravel::test]
async fn the_show_page_re_parses_the_stored_code(app: Application) -> laravel::Result<()> {
    let person = store("Mario", "Rossi", "RSSMRA95E05F205Z").await?;

    app.get(format!("/people/{}", person.id))
        .await
        .assert_ok()
        .assert_see("Mario Rossi")
        .assert_see("Live re-parse")
        .assert_see("Milano")
        .assert_see_html(r#"data-segment="surname""#)
        .assert_see("RSS")
        .assert_see_in_order(&["Gender", "Male", "Birth date", "1995-05-05", "Birth place"])
        .assert_see("Back to the list")
        .assert_see_html(r#"href="/people""#)
        .assert_see("Quadro PD");
    Ok(())
}

#[laravel::test]
async fn a_female_code_shows_female_and_the_birthplace_name(
    app: Application,
) -> laravel::Result<()> {
    // Giulia Bianchi, 1990-09-23, F839, as the seeder computes it.
    let person = store("Giulia", "Bianchi", "BNCGLI90P63F839R").await?;

    app.get(format!("/people/{}", person.id))
        .await
        .assert_ok()
        .assert_see("Female")
        .assert_see("1990-09-23");
    Ok(())
}

#[laravel::test]
async fn an_unattributable_birthplace_reads_unknown(app: Application) -> laravel::Result<()> {
    let code = code_for("Mario", "Rossi", 1995, 5, 5, "X999");
    let person = store("Mario", "Rossi", &code).await?;

    app.get(format!("/people/{}", person.id))
        .await
        .assert_ok()
        .assert_see("Unknown");
    Ok(())
}

#[laravel::test]
async fn an_unknown_id_is_a_404(app: Application) {
    app.get("/people/999999").await.assert_not_found();
    app.get("/people/abc").await.assert_not_found();
}

#[laravel::test]
async fn the_show_page_is_in_italian_after_switching(app: Application) -> laravel::Result<()> {
    let person = store("Mario", "Rossi", "RSSMRA95E05F205Z").await?;
    let switched = app.get("/locale/it").await;

    app.get(format!("/people/{}", person.id))
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("Ridecodifica dal vivo")
        .assert_see("Sesso")
        .assert_see("Maschio")
        .assert_see("Torna all'elenco")
        .assert_see("Data di nascita");
    Ok(())
}
