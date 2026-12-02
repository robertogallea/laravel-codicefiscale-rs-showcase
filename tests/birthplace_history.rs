use app::locale::Locale;
use app::translator;
use laravel::Application;
use laravel::testing::prelude::*;

/// The status block of one code, as the page renders it.
fn status(body: &str, code: &str) -> String {
    let start = body
        .find(&format!(r#"data-code="{code}""#))
        .unwrap_or_else(|| panic!("no section for {code}"));
    let rest = &body[start..];
    let end = rest.find("</section>").expect("a closed section");
    rest[..end].to_owned()
}

async fn on(app: &Application, date: &str) -> String {
    app.get(format!("/explore/birthplace-history?date={date}"))
        .await
        .assert_ok()
        .text()
}

#[laravel::test]
async fn the_page_arrives_with_1990_01_01_and_both_sections(app: Application) {
    app.get("/explore/birthplace-history")
        .await
        .assert_ok()
        .assert_see(r#"value="1990-01-01""#)
        .assert_see("Birth date")
        .assert_see("Historical resolution — G698 (Piperno → Priverno)")
        .assert_see("Never existed vs. existed, wrong date — X999")
        .assert_see("Quadro BH")
        .assert_see("7 of 9");
}

#[laravel::test]
async fn g698_resolves_each_era_by_date(app: Application) {
    for (date, name, province) in [
        ("1900-01-01", "Piperno", "RM"),
        ("1930-01-01", "Priverno", "RM"),
        ("2000-01-01", "Priverno", "LT"),
        // The rename date itself belongs to the new era.
        ("1928-09-09", "Priverno", "RM"),
    ] {
        let section = status(&on(&app, date).await, "G698");
        assert!(section.contains(r#"data-status="valid""#), "{date}");
        assert!(section.contains(&format!(">{name}</dd>")), "{date}");
        assert!(section.contains(&format!(">{province}</dd>")), "{date}");
    }
}

#[laravel::test]
async fn g698_existed_but_not_on_a_date_before_its_first_era(app: Application) {
    let section = status(&on(&app, "1850-01-01").await, "G698");
    assert!(section.contains(r#"data-status="not_valid_on_date""#));
    assert!(section.contains("Existed, but not valid on this date."));
}

#[laravel::test]
async fn x999_never_existed_on_any_date(app: Application) {
    for date in ["1850-01-01", "1990-01-01", "2020-06-30"] {
        let section = status(&on(&app, date).await, "X999");
        assert!(section.contains(r#"data-status="never_existed""#), "{date}");
        assert!(section.contains("Never existed."), "{date}");
    }
}

#[laravel::test]
async fn a_blank_date_shows_the_prompt_for_both_codes(app: Application) {
    let body = on(&app, "").await;
    for code in ["G698", "X999"] {
        let section = status(&body, code);
        assert!(section.contains(r#"data-status="no_date""#));
        assert!(section.contains("Enter a date to see the result."));
    }
}

#[laravel::test]
async fn an_unparseable_date_is_treated_as_blank(app: Application) {
    let section = status(&on(&app, "not-a-date").await, "G698");
    assert!(section.contains(r#"data-status="no_date""#));
}

#[laravel::test]
async fn the_date_input_updates_the_results_through_htmx(app: Application) {
    app.get("/explore/birthplace-history")
        .await
        .assert_see(r#"hx-get="/explore/birthplace-history""#)
        .assert_see(r##"hx-target="#history-results""##);

    let fragment = app
        .get("/explore/birthplace-history?date=1930-01-01")
        .header("hx-request", "true")
        .await
        .assert_ok()
        .text();
    assert!(fragment.contains(">Priverno</dd>"));
    assert!(!fragment.contains("<html"));
    assert!(!fragment.contains("Quadro BH"));
}

#[laravel::test]
async fn the_rust_note_explains_the_swappable_dataset(app: Application) {
    app.get("/explore/birthplace-history")
        .await
        .assert_see("codice-fiscale:update-places")
        .assert_see("without a restart");
}

#[laravel::test]
async fn the_page_is_in_italian_after_switching(app: Application) {
    let switched = app.get("/locale/it").await;

    app.get("/explore/birthplace-history?date=1850-01-01")
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("Quadro BH")
        .assert_see("7 di 9")
        .assert_see("Data di nascita")
        .assert_see("Risoluzione storica — G698 (Piperno → Priverno)")
        .assert_see("Esisteva, ma non era valido a questa data.")
        .assert_see("Mai esistito.")
        .assert_see("senza riavvio");

    app.get("/explore/birthplace-history?date=")
        .with_cookies_from(&switched)
        .await
        .assert_see("Inserisci una data per vedere il risultato.");

    let fragment = app
        .get("/explore/birthplace-history?date=2000-01-01")
        .header("hx-request", "true")
        .with_cookies_from(&switched)
        .await
        .text();
    assert!(fragment.contains("Provincia"));
}

#[test]
fn every_birthplace_history_message_exists_in_both_locales() {
    for key in
        translator::keys(Locale::En).filter(|key| key.starts_with("messages.birthplace_history."))
    {
        assert!(
            translator::keys(Locale::It).any(|it| it == key),
            "{key} is missing in it"
        );
    }
}
