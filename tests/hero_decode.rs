//! The hero tool's Decode tab, driven like a browser: the state lives in the
//! URL (`?mode=decode&cf=`), HTMX swaps the result panel and "Verify this
//! code" leads from Calculate to the decoded code.

use app::translator;
use codicefiscale::checksum;
use laravel::Application;
use laravel::testing::prelude::*;

/// The first 15 characters completed with their check character.
fn code(first15: &str) -> String {
    format!(
        "{first15}{}",
        checksum::calculate(first15).expect("15 characters")
    )
}

fn milano() -> String {
    code("RSSMRA95E05F205")
}

fn message(locale: app::locale::Locale, error: &str) -> String {
    translator::translate(locale, &format!("messages.decode.errors.{error}"), &[])
        // The page escapes apostrophes.
        .replace('\'', "&#039;")
}

fn english(error: &str) -> String {
    message(app::locale::Locale::En, error)
}

#[laravel::test]
async fn an_empty_input_shows_nothing(app: Application) {
    for url in ["/?mode=decode", "/?mode=decode&cf=", "/?cf=%20%20"] {
        app.get(url)
            .await
            .assert_ok()
            .assert_dont_see("data-decode-result")
            .assert_dont_see("data-decode-error");
    }
}

#[laravel::test]
async fn the_decode_form_is_a_get_form_that_pushes_the_url(app: Application) {
    app.get("/?mode=decode")
        .await
        .assert_ok()
        .assert_see_html(r#"hx-get="/""#)
        .assert_see_html(r#"hx-push-url="true""#)
        .assert_see_html(r#"name="cf""#)
        .assert_see_html(r#"name="mode" value="decode""#)
        .assert_see("Codice fiscale")
        .assert_see("e.g. RSSMRA95E05F205Z");
}

#[laravel::test]
async fn a_valid_code_shows_what_the_parser_returns(app: Application) {
    let cf = milano();

    app.get(format!("/?mode=decode&cf={cf}"))
        .await
        .assert_ok()
        .assert_see_html(r#"x-data="{ mode: 'decode' }""#)
        .assert_see_html("data-decode-result")
        .assert_see_in_order(&["RSS", "MRA", "95E05", "F205", &cf[15..]])
        .assert_see(&format!(r#"value="{cf}""#))
        .assert_see_html(r#"data-decoded="gender">Male<"#)
        .assert_see_html(r#"data-decoded="birth_date">1995-05-05<"#)
        .assert_see_html(r#"data-decoded="birth_place">Milano<"#)
        .assert_see("Omocodia variant")
        .assert_see_html(r#"data-omocodia="false">No<"#);
}

#[laravel::test]
async fn a_female_omocodia_variant_is_flagged(app: Application) {
    // 1990-09-23 in Napoli, with the second birth-year digit replaced (omocodia level 1).
    let cf = code("BNCGLI9LP63F839");

    app.get(format!("/?cf={cf}"))
        .await
        .assert_see_html(r#"data-decoded="gender">Female<"#)
        .assert_see_html(r#"data-decoded="birth_date">1990-09-23<"#)
        .assert_see_html(r#"data-decoded="birth_place">Napoli<"#)
        .assert_see_html(r#"data-omocodia="true">Yes<"#);
}

#[laravel::test]
async fn a_plain_get_with_cf_opens_decode_already_decoded(app: Application) {
    let cf = milano();

    for url in [format!("/?cf={cf}"), format!("/?mode=decode&cf={cf}")] {
        app.get(&url)
            .await
            .assert_ok()
            .assert_see_html(r#"x-data="{ mode: 'decode' }""#)
            .assert_see("<html")
            .assert_see("Milano");
    }
}

#[laravel::test]
async fn the_code_is_normalised_like_the_parser_does(app: Application) {
    let cf = milano().to_lowercase();

    app.get(format!("/?cf=%20{cf}%20"))
        .await
        .assert_see("Milano")
        .assert_see(&milano());
}

#[laravel::test]
async fn an_htmx_request_gets_only_the_decode_panel(app: Application) {
    let cf = milano();

    app.get(format!("/?mode=decode&cf={cf}"))
        .header("hx-request", "true")
        .await
        .assert_ok()
        .assert_see("Milano")
        .assert_dont_see("<html")
        .assert_dont_see("Explore every feature");
}

#[laravel::test]
async fn the_home_page_varies_on_the_htmx_header(app: Application) {
    let cf = milano();

    for hx in [false, true] {
        let request = app.get(format!("/?mode=decode&cf={cf}"));
        let response = if hx {
            request.header("hx-request", "true").await
        } else {
            request.await
        };
        assert_eq!(response.header("vary"), Some("hx-request"));
    }
}

#[laravel::test]
async fn a_female_code_is_not_reported_as_male_in_the_panel(app: Application) {
    app.get(format!("/?cf={}", code("BNCGLI90P63F839")))
        .header("hx-request", "true")
        .await
        .assert_see("Female")
        .assert_dont_see("Male<");
}

#[laravel::test]
async fn a_history_restore_request_gets_the_whole_page(app: Application) {
    let cf = milano();

    app.get(format!("/?mode=decode&cf={cf}"))
        .header("hx-request", "true")
        .header("hx-history-restore-request", "true")
        .await
        .assert_ok()
        .assert_see("<html");
}

#[laravel::test]
async fn a_malformed_code_gets_invalid_format(app: Application) {
    app.get("/?cf=ABC")
        .await
        .assert_ok()
        .assert_see_html("data-decode-error")
        .assert_see(&english("invalid_format"))
        .assert_dont_see("data-decode-result");
}

#[laravel::test]
async fn a_wrong_check_character_gets_invalid_checksum(app: Application) {
    let valid = milano();
    let wrong = if valid.ends_with('A') { 'B' } else { 'A' };
    let cf = format!("{}{wrong}", &valid[..15]);

    app.get(format!("/?cf={cf}"))
        .await
        .assert_see(&english("invalid_checksum"))
        .assert_dont_see(&english("invalid_format"));
}

#[laravel::test]
async fn a_31st_of_february_gets_invalid_date(app: Application) {
    let cf = code("RSSMRA95B31F205");

    app.get(format!("/?cf={cf}"))
        .await
        .assert_see(&english("invalid_date"));
}

#[laravel::test]
async fn an_absent_birthplace_gets_unknown_birth_place(app: Application) {
    let cf = code("RSSMRA95E05X999");

    app.get(format!("/?cf={cf}"))
        .await
        .assert_see(&english("unknown_birth_place"));
}

#[laravel::test]
async fn a_birthplace_that_ceased_gets_birth_place_not_attributable(app: Application) {
    // Y001 ceased in 1950; year 55 resolves to 1955.
    let cf = code("RSSMRA55E05Y001");

    app.get(format!("/?cf={cf}"))
        .await
        .assert_see(&english("birth_place_not_attributable"));
}

#[laravel::test]
async fn every_error_is_listed_joined_with_spaces(app: Application) {
    // A 31st of February in an absent place: both semantic errors at once.
    let cf = code("RSSMRA95B31X999");
    let both = format!(
        "{} {}",
        english("invalid_date"),
        english("unknown_birth_place")
    );

    app.get(format!("/?cf={cf}")).await.assert_see(&both);
}

#[laravel::test]
async fn a_birthplace_instituted_after_the_birth_date_is_attributable(app: Application) {
    // Z999 exists from 1990; year 50 resolves to 1950.
    let cf = code("RSSMRA50E05Z999");

    app.get(format!("/?cf={cf}"))
        .await
        .assert_see_html("data-decode-result")
        .assert_dont_see_html("data-decode-error")
        .assert_see("1950-05-05")
        .assert_see("Nuova Nazione");
}

#[laravel::test]
async fn verify_this_code_leads_to_the_decoded_generated_code(app: Application) {
    let generated = app
        .post("/calculate")
        .form([
            ("first_name", "Mario"),
            ("last_name", "Rossi"),
            ("birth_date", "1995-05-05"),
            ("gender", "M"),
            ("birth_place_code", "F205"),
        ])
        .await;
    let cf = milano();
    generated
        .assert_see("Verify this code")
        .assert_see_html(&format!(r#"href="/?mode=decode&amp;cf={cf}""#))
        .assert_see_html(r##"hx-target="#decode-panel""##)
        .assert_see_html(r#"hx-push-url="true""#);

    // Following the link, with or without HTMX.
    app.get(format!("/?mode=decode&cf={cf}"))
        .await
        .assert_see("Milano")
        .assert_see("1995-05-05");
}

#[laravel::test]
async fn nothing_to_verify_before_a_code_is_generated(app: Application) {
    app.get("/").await.assert_dont_see("Verify this code");
}

#[laravel::test]
async fn decode_speaks_italian_to_an_italian_visitor(app: Application) {
    let switched = app.get("/locale/it").await;
    let it = |key: &str| translator::translate(app::locale::Locale::It, key, &[]);

    app.get(format!("/?cf={}", milano()))
        .with_cookies_from(&switched)
        .await
        .assert_see_html(r#"data-decoded="gender">Maschio<"#)
        .assert_see_html(r#"data-decoded="birth_place">Milano<"#)
        .assert_see_html(&format!(
            r#"data-omocodia="false">{}<"#,
            it("messages.decode.result.no")
        ))
        .assert_see(&it("messages.decode.result.omocodia"));

    for (url, error) in [
        ("/?cf=ABC".to_owned(), "invalid_format"),
        (format!("/?cf={}", code("RSSMRA95B31F205")), "invalid_date"),
        (
            format!("/?cf={}", code("RSSMRA95E05X999")),
            "unknown_birth_place",
        ),
        (
            format!("/?cf={}", code("RSSMRA55E05Y001")),
            "birth_place_not_attributable",
        ),
    ] {
        app.get(&url)
            .with_cookies_from(&switched)
            .await
            .assert_see(&message(app::locale::Locale::It, error));
    }

    app.get("/?cf=RSSMRA95E05F205A")
        .with_cookies_from(&switched)
        .await
        .assert_see(&message(app::locale::Locale::It, "invalid_checksum"));
}
