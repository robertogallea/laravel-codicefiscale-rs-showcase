//! The validation rule page, driven like a browser: a CSRF-protected form that
//! posts, redirects back and shows the rule's message or a flash.

use app::testing;
use laravel::Application;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const PAGE: &str = "/explore/validation-rule";
const VALID: &str = "RSSMRA95E05F205Z";

fn configured_italian() -> Application {
    // The rule's locale follows the visitor, whatever the app-wide one says.
    testing::builder()
        .with_env("CODICEFISCALE_LOCALE", "it")
        .create()
}

fn configured_english() -> Application {
    testing::builder()
        .with_env("CODICEFISCALE_LOCALE", "en")
        .create()
}

async fn submit(app: &Application, page: &TestResponse, code: &str) -> TestResponse {
    app.post(PAGE)
        .from(PAGE)
        .with_cookies_from(page)
        .form([("codice_fiscale", code)])
        .await
}

#[laravel::test]
async fn the_page_shows_the_frame_the_tagline_and_the_form(app: Application) {
    app.get(PAGE)
        .await
        .assert_ok()
        .assert_see("Quadro VR")
        .assert_see("8 of 9")
        .assert_see("The plain validation rule")
        .assert_see("nothing but the bare codice_fiscale rule")
        .assert_see_html(r#"placeholder="e.g. RSSMRA95E05F205Z""#)
        .assert_see_html(r#"name="_token""#)
        .assert_see("Validate");
}

#[laravel::test]
async fn a_valid_post_redirects_back_and_the_next_get_shows_the_success_message(app: Application) {
    let page = app.get(PAGE).await;
    let posted = submit(&app, &page, VALID).await;
    posted.assert_redirect_back_without_errors();

    app.get(PAGE)
        .with_cookies_from(&posted)
        .await
        .assert_ok()
        .assert_see("Valid — RSSMRA95E05F205Z passed validation.");
}

#[laravel::test]
async fn the_success_message_shows_once(app: Application) {
    let page = app.get(PAGE).await;
    let posted = submit(&app, &page, VALID).await;
    let shown = app.get(PAGE).with_cookies_from(&posted).await;
    shown.assert_see("passed validation.");

    app.get(PAGE)
        .with_cookies_from(&shown)
        .await
        .assert_dont_see("passed validation.");
}

#[laravel::test]
async fn an_invalid_post_redirects_back_with_the_message_and_the_input(app: Application) {
    let page = app.get(PAGE).await;
    let posted = submit(&app, &page, "not-a-code").await;
    posted.assert_redirect_back_with_errors(&["codice_fiscale"]);

    app.get(PAGE)
        .with_cookies_from(&posted)
        .await
        .assert_ok()
        .assert_see_html(
            r#"role="alert">The codice fiscale is not a validly formatted codice fiscale.</p>"#,
        )
        .assert_see_html(r#"value="not-a-code""#)
        .assert_dont_see("passed validation.");
}

#[laravel::test]
async fn an_empty_post_is_a_required_error(app: Application) {
    let page = app.get(PAGE).await;
    submit(&app, &page, "")
        .await
        .assert_redirect_back_with_errors(&["codice_fiscale"]);
}

#[laravel::test]
async fn a_post_from_another_site_without_the_csrf_token_is_rejected(app: Application) {
    app.post(PAGE)
        .header("sec-fetch-site", "cross-site")
        .form([("codice_fiscale", VALID)])
        .await
        .assert_status(419);
}

#[laravel::test]
async fn a_post_from_another_site_with_the_csrf_token_is_accepted(app: Application) {
    // The token, not the request's origin, is what lets a write through.
    let page = app.get(PAGE).await;
    let token = page.text();
    let token = token
        .split(r#"name="_token" value=""#)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("the form carries a token");

    app.post(PAGE)
        .header("sec-fetch-site", "cross-site")
        .from(PAGE)
        .with_cookies_from(&page)
        .form([("_token", token), ("codice_fiscale", VALID)])
        .await
        .assert_redirect_back_without_errors();
}

#[laravel::test]
async fn a_lowercase_code_is_validated_and_echoed_as_typed(app: Application) {
    let page = app.get(PAGE).await;
    let posted = submit(&app, &page, "rssmra95e05f205z").await;
    posted.assert_redirect_back_without_errors();

    app.get(PAGE)
        .with_cookies_from(&posted)
        .await
        .assert_see("Valid — rssmra95e05f205z passed validation.");
}

#[laravel::test]
async fn italian_visitors_get_the_page_and_the_message_in_italian(app: Application) {
    let switched = app.get("/locale/it").await;
    app.get(PAGE)
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("Quadro VR")
        .assert_see("8 di 9")
        .assert_see("La regola di validazione elementare")
        .assert_see_html(r#"placeholder="es. RSSMRA95E05F205Z""#)
        .assert_see("Valida");

    let page = app.get(PAGE).with_cookies_from(&switched).await;
    let invalid = submit(&app, &page, "not-a-code").await;
    invalid.assert_redirect_back_with_errors(&["codice_fiscale"]);
    app.get(PAGE)
        .with_cookies_from(&invalid)
        .await
        .assert_see_html(
            r#"role="alert">Il campo codice fiscale non è un codice fiscale correttamente formattato.</p>"#,
        )
        .assert_see_html(r#"value="not-a-code""#);

    let page = app.get(PAGE).with_cookies_from(&switched).await;
    let valid = submit(&app, &page, VALID).await;
    app.get(PAGE)
        .with_cookies_from(&valid)
        .await
        .assert_see("Valido — RSSMRA95E05F205Z ha superato la validazione.");
}

#[laravel::test(app = configured_italian)]
async fn english_visitors_get_english_messages_even_when_the_app_is_configured_italian(
    app: Application,
) {
    let page = app.get(PAGE).await;
    let invalid = submit(&app, &page, "not-a-code").await;
    app.get(PAGE)
        .with_cookies_from(&invalid)
        .await
        .assert_see_html(
            r#"role="alert">The codice fiscale is not a validly formatted codice fiscale.</p>"#,
        )
        .assert_see_html(r#"value="not-a-code""#);
}

#[laravel::test(app = configured_english)]
async fn italian_visitors_get_italian_messages_even_when_the_app_is_configured_english(
    app: Application,
) {
    let switched = app.get("/locale/it").await;
    let page = app.get(PAGE).with_cookies_from(&switched).await;
    let invalid = submit(&app, &page, "not-a-code").await;
    app.get(PAGE)
        .with_cookies_from(&invalid)
        .await
        .assert_dont_see("is not a validly formatted codice fiscale")
        .assert_see_html(
            r#"role="alert">Il campo codice fiscale non è un codice fiscale correttamente formattato.</p>"#,
        );
}

#[laravel::test]
async fn an_empty_italian_post_gets_an_italian_required_message(app: Application) {
    let switched = app.get("/locale/it").await;
    let page = app.get(PAGE).with_cookies_from(&switched).await;
    let invalid = submit(&app, &page, "").await;
    app.get(PAGE)
        .with_cookies_from(&invalid)
        .await
        .assert_see("obbligatorio")
        .assert_dont_see("is required");
}
