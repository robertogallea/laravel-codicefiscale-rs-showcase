//! The hero tool's Calculate tab, driven like a browser: the birthplace search
//! fragment and the generate form.

use laravel::Application;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

fn form<'a>(overrides: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut fields = vec![
        ("first_name", "Giulia"),
        ("last_name", "Bianchi"),
        ("birth_date", "1990-09-23"),
        ("gender", "F"),
        ("birth_place_code", "F839"),
    ];
    for (name, value) in overrides {
        fields.retain(|(existing, _)| existing != name);
        fields.push((name, value));
    }
    fields
}

async fn italian(app: &Application) -> TestResponse {
    app.get("/locale/it").await
}

#[laravel::test]
async fn the_home_page_offers_calculate_by_default_with_its_form(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html(r#"x-data="{ mode: 'calculate' }""#)
        .assert_see("First name")
        .assert_see("Last name")
        .assert_see("Birth date")
        .assert_see("Gender")
        .assert_see("Male")
        .assert_see("Female")
        .assert_see("Search a comune or country…")
        .assert_see("Generate");
}

#[laravel::test]
async fn the_decode_tab_can_be_opened_from_the_url(app: Application) {
    app.get("/?mode=decode")
        .await
        .assert_ok()
        .assert_see_html(r#"x-data="{ mode: 'decode' }""#);
}

#[laravel::test]
async fn the_search_fragment_offers_domestic_and_foreign_labels(app: Application) {
    app.get("/birthplaces?q=mil")
        .header("hx-request", "true")
        .await
        .assert_ok()
        .assert_see("Milano (F205)")
        .assert_dont_see("Roma (H501)")
        .assert_dont_see("<html");

    app.get("/birthplaces?q=stati")
        .header("hx-request", "true")
        .await
        .assert_see("Stati Uniti d&#039;America (Z404)");
}

#[laravel::test]
async fn an_exact_code_query_offers_that_place(app: Application) {
    app.get("/birthplaces?q=H501")
        .header("hx-request", "true")
        .await
        .assert_see("Roma (H501)");
}

#[laravel::test]
async fn a_place_with_two_eras_is_offered_once(app: Application) {
    let response = app.get("/birthplaces?q=milano").await;

    response.assert_ok();
    assert_eq!(response.text().matches(r#"role="option""#).count(), 1);
}

#[laravel::test]
async fn an_empty_query_offers_nothing(app: Application) {
    app.get("/birthplaces?q=")
        .await
        .assert_ok()
        .assert_dont_see("(F205)")
        .assert_dont_see("role=\"option\"");
    app.get("/birthplaces")
        .await
        .assert_ok()
        .assert_dont_see("role=\"option\"");
}

#[laravel::test]
async fn a_query_matching_nothing_says_so_in_the_visitors_locale(app: Application) {
    app.get("/birthplaces?q=zzzz")
        .await
        .assert_see("No matches");

    let switched = italian(&app).await;
    app.get("/birthplaces?q=zzzz")
        .with_cookies_from(&switched)
        .await
        .assert_see("Nessun risultato");
}

#[laravel::test]
async fn generating_shows_the_code_as_a_five_segment_breakdown_with_tooltips_and_a_copy_button(
    app: Application,
) {
    // 1990-09-23, born in Napoli (F839), female: the PHP showcase's second profile.
    let response = app.post("/calculate").form(form(&[])).await;

    response
        .assert_ok()
        .assert_see_in_order(&["BNC", "GLI", "90P63", "F839", "R"])
        .assert_see_html(r#"data-segment="surname""#)
        .assert_see_html(r#"data-segment="name""#)
        .assert_see_html(r#"data-segment="date_gender""#)
        .assert_see_html(r#"data-segment="birthplace""#)
        .assert_see_html(r#"data-segment="checksum""#)
        .assert_see("Surname code")
        .assert_see("Check character")
        .assert_see("Copy")
        .assert_see("Copied!")
        .assert_see("BNCGLI90P63F839R");
}

#[laravel::test]
async fn a_new_result_replaces_the_previous_one(app: Application) {
    let first = app.post("/calculate").form(form(&[])).await;
    first.assert_see("BNCGLI90P63F839R");

    let second = app
        .post("/calculate")
        .with_cookies_from(&first)
        .form(form(&[
            ("first_name", "Mario"),
            ("last_name", "Rossi"),
            ("birth_date", "1995-05-05"),
            ("gender", "M"),
            ("birth_place_code", "F205"),
        ]))
        .await;

    second
        .assert_see("RSSMRA95E05F205Z")
        .assert_dont_see("BNCGLI90P63F839R");
}

#[laravel::test]
async fn an_htmx_request_gets_only_the_calculate_panel(app: Application) {
    app.post("/calculate")
        .header("hx-request", "true")
        .form(form(&[]))
        .await
        .assert_ok()
        .assert_see("BNCGLI90P63F839R")
        .assert_dont_see("<html")
        .assert_dont_see("Explore every feature");
}

#[laravel::test]
async fn a_plain_post_renders_the_whole_home_page_with_the_result(app: Application) {
    app.post("/calculate")
        .form(form(&[]))
        .await
        .assert_ok()
        .assert_see("<html")
        .assert_see("Explore every feature")
        .assert_see("BNCGLI90P63F839R");
}

#[laravel::test]
async fn the_submitted_values_stay_in_the_form_and_the_chosen_place_in_the_search_box(
    app: Application,
) {
    app.post("/calculate")
        .form(form(&[("first_name", "")]))
        .await
        .assert_see_html(r#"value="Bianchi""#)
        .assert_see_html(r#"value="1990-09-23""#)
        .assert_see_html(r#"value="Napoli (F839)""#)
        .assert_see_html(r#"name="birth_place_code" value="F839""#);
}

#[laravel::test]
async fn a_missing_birthplace_asks_to_select_one_from_the_suggestions(app: Application) {
    app.post("/calculate")
        .form(form(&[("birth_place_code", "")]))
        .await
        .assert_status(422)
        .assert_see("Select a birthplace from the suggestions.")
        .assert_dont_see("data-segment");
}

#[laravel::test]
async fn a_malformed_birthplace_gives_the_same_message(app: Application) {
    for code in ["ND", "f839", "F8399", "1234"] {
        app.post("/calculate")
            .form(form(&[("birth_place_code", code)]))
            .await
            .assert_see("Select a birthplace from the suggestions.");
    }
}

#[laravel::test]
async fn a_code_shaped_birthplace_the_dataset_lacks_still_generates(app: Application) {
    // Generation needs no dataset; X999 is a structurally valid code.
    app.post("/calculate")
        .form(form(&[("birth_place_code", "X999")]))
        .await
        .assert_ok()
        .assert_see("BNCGLI90P63X999");
}

#[laravel::test]
async fn missing_required_fields_get_a_translated_error_each(app: Application) {
    app.post("/calculate")
        .form(form(&[
            ("first_name", ""),
            ("last_name", ""),
            ("birth_date", ""),
        ]))
        .await
        .assert_status(422)
        .assert_see("The first name field is required.")
        .assert_see("The last name field is required.")
        .assert_see("The birth date field is required.");
}

#[laravel::test]
async fn names_are_limited_to_255_characters(app: Application) {
    let long = "a".repeat(256);
    app.post("/calculate")
        .form(form(&[("last_name", long.as_str())]))
        .await
        .assert_status(422)
        .assert_see("The last name field must not be greater than 255 characters.");
}

#[laravel::test]
async fn the_birth_date_must_be_a_real_date(app: Application) {
    for date in ["not a date", "1990-02-31", "1990-13-01"] {
        app.post("/calculate")
            .form(form(&[("birth_date", date)]))
            .await
            .assert_status(422)
            .assert_see("The birth date field must be a valid date.");
    }
}

#[laravel::test]
async fn the_gender_must_be_m_or_f(app: Application) {
    app.post("/calculate")
        .form(form(&[("gender", "X")]))
        .await
        .assert_status(422)
        .assert_see("The selected gender is invalid.");
}

#[laravel::test]
async fn an_htmx_validation_failure_is_swapped_in_place(app: Application) {
    app.post("/calculate")
        .header("hx-request", "true")
        .form(form(&[("first_name", "")]))
        .await
        .assert_ok()
        .assert_see("The first name field is required.")
        .assert_dont_see("<html");
}

#[laravel::test]
async fn everything_is_in_italian_for_an_italian_visitor(app: Application) {
    let switched = italian(&app).await;

    app.get("/")
        .with_cookies_from(&switched)
        .await
        .assert_see("Nome")
        .assert_see("Cognome")
        .assert_see("Data di nascita")
        .assert_see("Sesso")
        .assert_see("Cerca un comune o uno stato estero…")
        .assert_see("Genera");

    let result = app
        .post("/calculate")
        .with_cookies_from(&switched)
        .form(form(&[]))
        .await;
    result
        .assert_see("BNCGLI90P63F839R")
        .assert_see("Codice cognome")
        .assert_see("Copia")
        .assert_see("Copiato!");

    app.post("/calculate")
        .with_cookies_from(&switched)
        .form(form(&[("first_name", ""), ("birth_place_code", "ND")]))
        .await
        .assert_status(422)
        .assert_see("Seleziona un luogo di nascita dai suggerimenti.")
        .assert_see("obbligatorio");
}
