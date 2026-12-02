//! Person matching inside the hero tool's Decode tab, driven like a browser:
//! the switch is a GET that keeps the code (`?match=1`), the form posts to
//! `/decode/match` and each of the five fields gets a badge.

use app::locale::Locale;
use app::translator;
use codicefiscale::checksum;
use laravel::Application;
use laravel::testing::prelude::*;

fn milano() -> String {
    let first15 = "RSSMRA95E05F205";
    format!(
        "{first15}{}",
        checksum::calculate(first15).expect("15 characters")
    )
}

fn napoli() -> String {
    let first15 = "BNCGLI90P63F839";
    format!(
        "{first15}{}",
        checksum::calculate(first15).expect("15 characters")
    )
}

fn it(key: &str) -> String {
    translator::translate(Locale::It, key, &[])
}

/// The badges of a page, in field order: `first_name:matched`, ...
fn badges(page: &str) -> Vec<String> {
    page.split("data-match-field=\"")
        .skip(1)
        .map(|rest| {
            let field = rest.split('"').next().unwrap_or_default();
            let status = rest
                .split("data-match-status=\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or_default();
            format!("{field}:{status}")
        })
        .collect()
}

/// A complete, correct person for `milano()`.
fn mario() -> Vec<(&'static str, String)> {
    vec![
        ("cf", milano()),
        ("first_name", "Mario".to_owned()),
        ("last_name", "Rossi".to_owned()),
        ("birth_date", "1995-05-05".to_owned()),
        ("gender", "M".to_owned()),
        ("birth_place_code", "F205".to_owned()),
    ]
}

fn with(
    mut form: Vec<(&'static str, String)>,
    field: &'static str,
    value: &str,
) -> Vec<(&'static str, String)> {
    form.retain(|(name, _)| *name != field);
    form.push((field, value.to_owned()));
    form
}

#[laravel::test]
async fn nothing_match_related_shows_without_a_decoded_code(app: Application) {
    for url in ["/?mode=decode&match=1", "/?mode=decode", "/?cf=ABC&match=1"] {
        app.get(url)
            .await
            .assert_ok()
            .assert_dont_see("data-match-toggle")
            .assert_dont_see("data-match-form")
            .assert_dont_see("Also check against a person");
    }
}

#[laravel::test]
async fn a_valid_decode_offers_the_switch_with_the_form_hidden(app: Application) {
    let cf = milano();

    app.get(format!("/?cf={cf}"))
        .await
        .assert_see_html("data-match-toggle")
        .assert_see("Also check against a person")
        .assert_see_html(&format!(
            r#"hx-get="/?mode=decode&amp;cf={cf}&amp;match=1""#
        ))
        .assert_dont_see("data-match-form");
}

#[laravel::test]
async fn match_one_starts_with_the_switch_on_and_the_form_open(app: Application) {
    let cf = milano();

    app.get(format!("/?cf={cf}&match=1"))
        .await
        .assert_see_html("data-match-form")
        .assert_see_html(r#"action="/decode/match""#)
        .assert_see_html(r#"hx-post="/decode/match""#)
        .assert_see_html(&format!(r#"name="cf" value="{cf}""#))
        // Decoding another code keeps the switch on.
        .assert_see_html(r#"name="match" value="1""#)
        .assert_see_html(r#"name="gender" value="" checked"#)
        .assert_see("Unspecified")
        .assert_see_html(r#"name="birth_place_code""#)
        // Switching off links back to the plain decode.
        .assert_see_html(&format!(r#"hx-get="/?mode=decode&amp;cf={cf}""#))
        .assert_dont_see_html("data-match-status");
}

#[laravel::test]
async fn matching_every_field_gives_five_matched_badges(app: Application) {
    let page = app.post("/decode/match").form(mario()).await;

    page.assert_ok()
        .assert_see("Matched")
        .assert_see_html("data-match-form");
    assert_eq!(
        badges(&page.text()),
        [
            "first_name:matched",
            "last_name:matched",
            "birth_date:matched",
            "birth_place:matched",
            "gender:matched",
        ]
    );
}

#[laravel::test]
async fn a_wrong_gender_mismatches_gender_only(app: Application) {
    let page = app
        .post("/decode/match")
        .form(with(mario(), "gender", "F"))
        .await;

    assert_eq!(
        badges(&page.text()),
        [
            "first_name:matched",
            "last_name:matched",
            "birth_date:matched",
            "birth_place:matched",
            "gender:mismatched",
        ]
    );
    page.assert_see("Mismatched");
}

#[laravel::test]
async fn a_blank_birthplace_is_skipped(app: Application) {
    let page = app
        .post("/decode/match")
        .form(with(mario(), "birth_place_code", ""))
        .await;

    page.assert_ok().assert_see("Skipped");
    assert_eq!(badges(&page.text())[3], "birth_place:skipped");
    assert_eq!(
        badges(&page.text())
            .iter()
            .filter(|b| b.ends_with("matched"))
            .count(),
        4
    );
}

#[laravel::test]
async fn a_blank_date_is_skipped_never_today(app: Application) {
    let page = app
        .post("/decode/match")
        .form(with(mario(), "birth_date", ""))
        .await;

    assert_eq!(badges(&page.text())[2], "birth_date:skipped");
}

#[laravel::test]
async fn an_empty_form_skips_all_five_fields(app: Application) {
    let page = app
        .post("/decode/match")
        .form([("cf", milano().as_str()), ("gender", "")])
        .await;

    assert_eq!(
        badges(&page.text()),
        [
            "first_name:skipped",
            "last_name:skipped",
            "birth_date:skipped",
            "birth_place:skipped",
            "gender:skipped",
        ]
    );
}

#[laravel::test]
async fn a_malformed_birthplace_gets_the_select_a_birthplace_error(app: Application) {
    let page = app
        .post("/decode/match")
        .form(with(
            with(mario(), "birth_place_code", "Milano"),
            "q",
            "Mil",
        ))
        .await;

    page.assert_status(422)
        .assert_see("Select a birthplace from the suggestions.")
        // What was typed in the search box is not lost.
        .assert_see_html(r#"value="Mil""#)
        .assert_dont_see_html("data-match-status")
        // The decoded result stays on the page.
        .assert_see_html("data-decode-result");
}

#[laravel::test]
async fn a_malformed_date_gets_a_field_error(app: Application) {
    let page = app
        .post("/decode/match")
        .form(with(mario(), "birth_date", "2023-02-30"))
        .await;

    page.assert_status(422)
        .assert_see("birth date")
        .assert_dont_see_html("data-match-status");
    let page = app
        .post("/decode/match")
        .form(with(mario(), "birth_date", "soon"))
        .await;
    page.assert_status(422)
        .assert_dont_see_html("data-match-status");
}

#[laravel::test]
async fn an_htmx_post_gets_only_the_decode_panel(app: Application) {
    app.post("/decode/match")
        .header("hx-request", "true")
        .form(mario())
        .await
        .assert_ok()
        .assert_see_html("data-match-status")
        .assert_dont_see("<html")
        .assert_dont_see("Explore every feature");
}

#[laravel::test]
async fn the_submitted_values_stay_in_the_form(app: Application) {
    app.post("/decode/match")
        .form(with(mario(), "gender", "F"))
        .await
        .assert_see_html(r#"value="Mario""#)
        .assert_see_html(r#"value="Rossi""#)
        .assert_see_html(r#"value="1995-05-05""#)
        .assert_see_html(r#"name="gender" value="F" checked"#)
        .assert_see_html(r#"name="birth_place_code" value="F205""#)
        .assert_see_html(r#"value="Milano"#);
}

#[laravel::test]
async fn decoding_a_different_code_clears_the_previous_badges(app: Application) {
    app.post("/decode/match")
        .form(mario())
        .await
        .assert_see_html("data-match-status");

    // The next decode is a fresh GET: no badges, nothing carried over.
    app.get(format!("/?cf={}&match=1", napoli()))
        .await
        .assert_see_html("data-match-form")
        .assert_dont_see_html("data-match-status")
        .assert_dont_see_html(r#"value="Mario""#);
}

#[laravel::test]
async fn a_code_that_is_no_longer_valid_shows_no_match_ui(app: Application) {
    let page = app
        .post("/decode/match")
        .form(with(mario(), "cf", "ABC"))
        .await;

    page.assert_see_html("data-decode-error")
        .assert_dont_see_html("data-match-status")
        .assert_dont_see_html("data-match-form");
}

#[laravel::test]
async fn person_matching_speaks_italian(app: Application) {
    let switched = app.get("/locale/it").await;

    app.get(format!("/?cf={}&match=1", milano()))
        .with_cookies_from(&switched)
        .await
        .assert_see(&it("messages.decode.match.toggle"))
        .assert_see(&it("messages.decode.match.gender_unspecified"))
        .assert_see(&it("messages.decode.match.submit"));

    let wrong = with(with(mario(), "gender", "F"), "birth_place_code", "");
    app.post("/decode/match")
        .with_cookies_from(&switched)
        .form(wrong)
        .await
        .assert_see(&it("messages.decode.match.mismatched"))
        .assert_see(&it("messages.decode.match.matched"))
        .assert_see(&it("messages.decode.match.skipped"));

    app.post("/decode/match")
        .with_cookies_from(&switched)
        .form(with(mario(), "birth_place_code", "x"))
        .await
        .assert_status(422)
        .assert_see(&it("messages.hero.fields.birth_place_unresolved"));
    app.post("/decode/match")
        .with_cookies_from(&switched)
        .form(with(mario(), "birth_date", "soon"))
        .await
        .assert_status(422)
        .assert_see(&translator::validation_message(Locale::It, "date").replace(
            ":attribute",
            &it("messages.hero.fields.birth_date").to_lowercase(),
        ));
}
