//! People: create, driven like a browser: the form, the sibling-matched
//! codice fiscale, the duplicate check and the rate limit.

mod support;

use std::net::IpAddr;

use app::models::Person;
use laravel::Application;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use support::store;

/// Mario Rossi, 1995-05-05, born in Milano (F205), male.
const MARIO: &str = "RSSMRA95E05F205Z";

fn form<'a>(overrides: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut fields = vec![
        ("first_name", "Mario"),
        ("last_name", "Rossi"),
        ("birth_date", "1995-05-05"),
        ("gender", "M"),
        ("birth_place_code", "F205"),
        ("codice_fiscale", MARIO),
    ];
    for (name, value) in overrides {
        fields.retain(|(existing, _)| existing != name);
        fields.push((name, value));
    }
    fields
}

async fn submit(app: &Application, overrides: &[(&str, &str)]) -> TestResponse {
    app.post("/people").form(form(overrides)).await
}

async fn count() -> laravel::Result<u64> {
    Person::query().count().await
}

#[laravel::test]
async fn the_create_page_shows_the_frame_and_every_field(app: Application) {
    app.get("/people/create")
        .await
        .assert_ok()
        .assert_see("Quadro PD")
        .assert_see("9 of 9")
        .assert_see("Add a person")
        .assert_see("First name")
        .assert_see("Last name")
        .assert_see("Birth date")
        .assert_see("Gender")
        .assert_see("Male")
        .assert_see("Female")
        .assert_see("Birth place")
        .assert_see("Search a comune or country…")
        .assert_see("Codice fiscale")
        .assert_see_html(r#"placeholder="e.g. RSSMRA95E05F205Z""#)
        .assert_see_html(r#"name="_token""#)
        .assert_see_html(r#"action="/people""#)
        .assert_see("Create");
}

#[laravel::test]
async fn male_is_the_default_gender(app: Application) {
    app.get("/people/create")
        .await
        .assert_see_html(r#"<input type="radio" name="gender" value="M" checked>"#);
}

#[laravel::test]
async fn the_create_page_speaks_italian_to_an_italian_visitor(app: Application) {
    let switched = app.get("/locale/it").await;

    app.get("/people/create")
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("Aggiungi una persona")
        .assert_see("Cognome");
}

#[laravel::test]
async fn a_matching_submission_creates_the_person_and_redirects_to_their_page(
    app: Application,
) -> laravel::Result<()> {
    let response = submit(&app, &[]).await;

    let person = Person::query().first().await?.expect("a stored person");
    response.assert_redirect_to(format!("/people/{}", person.id));
    assert_eq!(count().await?, 1);
    assert_eq!(
        (person.first_name.as_str(), person.last_name.as_str()),
        ("Mario", "Rossi")
    );
    assert_eq!(person.codice_fiscale.as_str(), MARIO);

    app.get(format!("/people/{}", person.id))
        .await
        .assert_ok()
        .assert_see("Mario Rossi");
    Ok(())
}

#[laravel::test]
async fn the_code_is_stored_in_its_canonical_form(app: Application) -> laravel::Result<()> {
    submit(&app, &[("codice_fiscale", "  rssmra95e05f205z ")])
        .await
        .assert_redirect();

    let person = Person::query().first().await?.expect("a stored person");
    assert_eq!(person.codice_fiscale.as_str(), MARIO);
    Ok(())
}

#[laravel::test]
async fn a_gender_mismatch_names_gender_and_creates_nothing(
    app: Application,
) -> laravel::Result<()> {
    submit(&app, &[("gender", "F")])
        .await
        .assert_status(422)
        .assert_see("The codice fiscale does not match the provided gender.")
        .assert_see_html(r#"<input type="radio" name="gender" value="F" checked>"#)
        .assert_see_html(r#"value="Mario""#);

    assert_eq!(count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_gender_mismatch_reads_in_italian_for_an_italian_visitor(
    app: Application,
) -> laravel::Result<()> {
    let switched = app.get("/locale/it").await;

    app.post("/people")
        .with_cookies_from(&switched)
        .form(form(&[("gender", "F")]))
        .await
        .assert_status(422)
        .assert_see("Il campo codice fiscale non corrisponde al valore fornito per gender.");

    assert_eq!(count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn every_sibling_that_mismatches_is_reported(app: Application) -> laravel::Result<()> {
    for (field, value) in [
        ("first_name", "Luigi"),
        ("last_name", "Verdi"),
        ("birth_date", "1995-05-06"),
        ("birth_place_code", "H501"),
    ] {
        submit(&app, &[(field, value)])
            .await
            .assert_status(422)
            .assert_see(&format!(
                "The codice fiscale does not match the provided {field}."
            ));
    }

    assert_eq!(count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_malformed_code_gives_the_format_error(app: Application) -> laravel::Result<()> {
    submit(&app, &[("codice_fiscale", "not-a-code")])
        .await
        .assert_status(422)
        .assert_see("The codice fiscale is not a validly formatted codice fiscale.")
        .assert_dont_see("does not match the provided");

    assert_eq!(count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_malformed_code_gives_the_italian_format_error_to_an_italian_visitor(app: Application) {
    let switched = app.get("/locale/it").await;

    app.post("/people")
        .with_cookies_from(&switched)
        .form(form(&[("codice_fiscale", "not-a-code")]))
        .await
        .assert_status(422)
        .assert_see("Il campo codice fiscale non è un codice fiscale correttamente formattato.");
}

#[laravel::test]
async fn a_missing_code_is_required(app: Application) {
    submit(&app, &[("codice_fiscale", "")])
        .await
        .assert_status(422)
        .assert_see("The codice fiscale field is required.");
}

#[laravel::test]
async fn the_personal_fields_follow_calculates_rules(app: Application) {
    submit(
        &app,
        &[
            ("first_name", ""),
            ("birth_date", "nope"),
            ("birth_place_code", ""),
        ],
    )
    .await
    .assert_status(422)
    .assert_see("The first name field is required.")
    .assert_see("The birth date field must be a valid date.")
    .assert_see("Select a birthplace from the suggestions.");
}

#[laravel::test]
async fn a_duplicate_code_gets_the_already_exists_error_in_any_case_or_padding(
    app: Application,
) -> laravel::Result<()> {
    store("Mario", "Rossi", MARIO).await?;

    for code in [MARIO, "rssmra95e05f205z", "  RSSMRA95E05F205Z  "] {
        submit(&app, &[("codice_fiscale", code)])
            .await
            .assert_status(422)
            .assert_see("A person with this codice fiscale already exists.");
    }

    assert_eq!(count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn the_duplicate_error_reads_in_italian_for_an_italian_visitor(
    app: Application,
) -> laravel::Result<()> {
    store("Mario", "Rossi", MARIO).await?;
    let switched = app.get("/locale/it").await;

    app.post("/people")
        .with_cookies_from(&switched)
        .form(form(&[]))
        .await
        .assert_status(422)
        .assert_see("Esiste già una persona con questo codice fiscale.");
    Ok(())
}

/// Five distinct matching people, each with their own code.
fn distinct(n: usize) -> Vec<(String, String)> {
    (1..=n)
        .map(|day| {
            let code = support::code_for("Anna", "Neri", 1990, 1, day as i8, "F205");
            (format!("1990-01-{day:02}"), code)
        })
        .collect()
}

async fn create_distinct(app: &Application, day: usize, ip: [u8; 4]) -> TestResponse {
    let (date, code) = distinct(day).pop().expect("a person");
    app.post("/people")
        .with_ip(IpAddr::from(ip))
        .form(form(&[
            ("first_name", "Anna"),
            ("last_name", "Neri"),
            ("birth_date", date.as_str()),
            ("codice_fiscale", code.as_str()),
        ]))
        .await
}

#[laravel::test]
async fn the_sixth_creation_from_one_address_is_blocked_with_no_row(
    app: Application,
) -> laravel::Result<()> {
    for day in 1..=5 {
        create_distinct(&app, day, [203, 0, 113, 7])
            .await
            .assert_redirect();
    }
    assert_eq!(count().await?, 5);

    create_distinct(&app, 6, [203, 0, 113, 7])
        .await
        .assert_status(429)
        .assert_see(
            "Too many people were created from this address. Please try again in a few minutes.",
        );
    assert_eq!(count().await?, 5);
    Ok(())
}

#[laravel::test]
async fn the_limit_is_per_address(app: Application) -> laravel::Result<()> {
    for day in 1..=5 {
        create_distinct(&app, day, [203, 0, 113, 7])
            .await
            .assert_redirect();
    }

    create_distinct(&app, 6, [203, 0, 113, 8])
        .await
        .assert_redirect();
    assert_eq!(count().await?, 6);
    Ok(())
}

#[laravel::test]
async fn invalid_attempts_do_not_count_toward_the_limit(app: Application) -> laravel::Result<()> {
    for _ in 0..8 {
        submit(&app, &[("gender", "F")]).await.assert_status(422);
    }
    store("Luca", "Verdi", "VRDLCU78T01L219R").await?;
    // A duplicate is invalid too.
    submit(&app, &[("codice_fiscale", "VRDLCU78T01L219R")])
        .await
        .assert_status(422);

    for day in 1..=5 {
        create_distinct(&app, day, [127, 0, 0, 1])
            .await
            .assert_redirect();
    }
    assert_eq!(count().await?, 6);
    Ok(())
}

#[laravel::test]
async fn the_limit_message_reads_in_italian_for_an_italian_visitor(
    app: Application,
) -> laravel::Result<()> {
    for day in 1..=5 {
        create_distinct(&app, day, [203, 0, 113, 7])
            .await
            .assert_redirect();
    }
    let switched = app.get("/locale/it").await;
    let (date, code) = distinct(6).pop().expect("a person");

    app.post("/people")
        .with_ip(IpAddr::from([203, 0, 113, 7]))
        .with_cookies_from(&switched)
        .form(form(&[
            ("first_name", "Anna"),
            ("last_name", "Neri"),
            ("birth_date", date.as_str()),
            ("codice_fiscale", code.as_str()),
        ]))
        .await
        .assert_status(429)
        .assert_see("Sono state create troppe persone da questo indirizzo");
    assert_eq!(count().await?, 5);
    Ok(())
}
