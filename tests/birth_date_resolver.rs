//! The birth-year resolution playground, driven like a browser. Every state is
//! a GET: the debounced HTMX form asks for the `result` fragment of the same URL.

use laravel::Application;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const PATH: &str = "/explore/birth-date-resolver";

async fn htmx(app: &Application, query: &str) -> TestResponse {
    app.get(format!("{PATH}?{query}"))
        .header("hx-request", "true")
        .await
}

fn resolved(date: &str) -> String {
    format!(r#"data-resolved="{date}""#)
}

#[laravel::test]
async fn the_page_arrives_prefilled_inside_the_frame(app: Application) {
    app.get(PATH)
        .await
        .assert_ok()
        .assert_see("Quadro BD")
        .assert_see("6 of 9")
        .assert_see("Birth-year resolution playground")
        .assert_see_html(r#"name="month" type="number" min="1" max="12" value="5""#)
        .assert_see_html(r#"name="day" type="number" min="1" max="31" value="20""#)
        .assert_see_html(r#"name="year" type="text" maxlength="2" value="26""#)
        .assert_see_html(r#"name="max_age" type="number" min="0" value="120""#)
        .assert_see_html(r#"name="birth_place_code" value="F205""#)
        .assert_see_html(r#"value="Milano (F205)""#)
        .assert_see("Possible years")
        .assert_see("Resolved birth date")
        .assert_see("the resolver also checks birthplace history");
}

#[laravel::test]
async fn the_form_is_a_debounced_htmx_get_that_keeps_the_url_linkable(app: Application) {
    app.get(PATH)
        .await
        .assert_see_html(r#"hx-get="/explore/birth-date-resolver""#)
        .assert_see_html(r#"hx-trigger="input[target.name!='q'] delay:400ms, change delay:400ms""#)
        .assert_see_html(r#"hx-replace-url="true""#)
        // The search box's own requests must not replace the URL.
        .assert_see_html(r#"hx-replace-url="false""#);
}

#[laravel::test]
async fn the_default_state_shows_both_centuries_and_resolves_to_the_younger(app: Application) {
    let body = app.get(PATH).await.text();
    assert!(body.contains(">1926, 2026</dd>"));
    assert!(body.contains(&resolved("2026-05-20")));
    assert!(body.contains(">2026-05-20</dd>"));
}

#[laravel::test]
async fn an_htmx_request_gets_only_the_result_block(app: Application) {
    htmx(
        &app,
        "month=5&day=20&year=26&max_age=120&birth_place_code=F205",
    )
    .await
    .assert_ok()
    .assert_see("2026-05-20")
    .assert_dont_see("<html")
    .assert_dont_see("Quadro BD");
}

#[laravel::test]
async fn a_maximum_age_excluding_the_older_candidate_when_the_younger_is_in_the_future_has_no_date(
    app: Application,
) {
    // 1950 is too old for a maximum age of 10, 2050 has not happened.
    let body = app
        .get(format!(
            "{PATH}?month=5&day=20&year=50&max_age=10&birth_place_code=F205"
        ))
        .await
        .text();
    assert!(body.contains(">1950, 2050</dd>"));
    assert!(body.contains("No plausible date — neither candidate satisfies the maximum age"));
    assert!(!body.contains("data-resolved="));
}

#[laravel::test]
async fn a_birthplace_valid_at_one_candidate_settles_the_tie_until_the_age_excludes_it(
    app: Application,
) {
    // Y001 ceased in 1950: only 1926 is attributable.
    let tie = htmx(
        &app,
        "month=5&day=20&year=26&max_age=120&birth_place_code=Y001",
    )
    .await
    .text();
    assert!(tie.contains(&resolved("1926-05-20")));
    // Milan is valid at both, so the younger wins.
    let milan = htmx(
        &app,
        "month=5&day=20&year=26&max_age=120&birth_place_code=F205",
    )
    .await
    .text();
    assert!(milan.contains(&resolved("2026-05-20")));
    // Once the maximum age excludes 1926 only 2026 is plausible.
    let fallback = htmx(
        &app,
        "month=5&day=20&year=26&max_age=50&birth_place_code=Y001",
    )
    .await
    .text();
    assert!(fallback.contains(&resolved("2026-05-20")));
}

#[laravel::test]
async fn the_29_february_of_year_00_resolves_to_2000_only(app: Application) {
    let body = htmx(
        &app,
        "month=2&day=29&year=00&max_age=120&birth_place_code=F205",
    )
    .await
    .text();
    assert!(body.contains(">1900, 2000</dd>"));
    assert!(body.contains(&resolved("2000-02-29")));
}

#[laravel::test]
async fn the_year_is_clamped_to_0_99(app: Application) {
    let body = htmx(
        &app,
        "month=5&day=20&year=150&max_age=120&birth_place_code=F205",
    )
    .await
    .text();
    assert!(body.contains(">1999, 2099</dd>"));
    let body = htmx(
        &app,
        "month=5&day=20&year=-4&max_age=120&birth_place_code=F205",
    )
    .await
    .text();
    assert!(body.contains(">1900, 2000</dd>"));
}

#[laravel::test]
async fn a_blank_field_gives_no_plausible_date_and_entering_a_value_recovers(app: Application) {
    for query in [
        "month=&day=20&year=26&max_age=120&birth_place_code=F205",
        "month=5&day=&year=26&max_age=120&birth_place_code=F205",
        "month=5&day=20&year=26&max_age=&birth_place_code=F205",
        "month=5&day=20&year=26&max_age=120&birth_place_code=",
    ] {
        let body = htmx(&app, query).await.text();
        assert!(body.contains("No plausible date"), "{query}");
        assert!(body.contains(">1926, 2026</dd>"), "{query}");
    }

    // A blank year shows no possible years either.
    let body = htmx(
        &app,
        "month=5&day=20&year=&max_age=120&birth_place_code=F205",
    )
    .await
    .assert_ok()
    .text();
    assert!(body.contains("No plausible date"));
    assert!(!body.contains("1926"));

    htmx(
        &app,
        "month=5&day=20&year=26&max_age=120&birth_place_code=F205",
    )
    .await
    .assert_see("2026-05-20");
}

#[laravel::test]
async fn impossible_values_give_no_plausible_date_without_errors(app: Application) {
    for query in [
        "month=13&day=20&year=26&max_age=120&birth_place_code=F205",
        "month=2&day=31&year=26&max_age=120&birth_place_code=F205",
        "month=abc&day=20&year=26&max_age=120&birth_place_code=F205",
        "month=5&day=20&year=xx&max_age=120&birth_place_code=F205",
        "month=5&day=20&year=26&max_age=-3&birth_place_code=F205",
        "month=5&day=20&year=26&max_age=120&birth_place_code=nope",
        "month=99999999999&day=20&year=26&max_age=999999999999&birth_place_code=F205",
    ] {
        htmx(&app, query)
            .await
            .assert_ok()
            .assert_see("No plausible date");
    }
}

#[laravel::test]
async fn the_page_is_in_italian_for_an_italian_visitor(app: Application) {
    let switched = app.get("/locale/it").await;
    app.get(PATH)
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("anno di nascita")
        .assert_see("Anni possibili")
        .assert_see("Data di nascita risolta")
        .assert_see("massima plausibile");
    app.get(format!(
        "{PATH}?month=5&day=20&year=50&max_age=10&birth_place_code=F205"
    ))
    .header("hx-request", "true")
    .with_cookies_from(&switched)
    .await
    .assert_see("Nessuna data plausibile");
}
