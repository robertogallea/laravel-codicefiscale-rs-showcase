use std::collections::BTreeSet;

use app::locale::Locale;
use app::translator::{keys, translate, validation_message};
use laravel::validation::{Rule, Rules, ValidationError};
use serde_json::json;

fn key_set(locale: Locale) -> BTreeSet<&'static str> {
    keys(locale).collect()
}

/// The `:placeholder` names a message uses.
fn placeholders(message: &str) -> BTreeSet<String> {
    message
        .split(':')
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

#[laravel::test]
fn every_key_exists_in_both_locales() {
    let english = key_set(Locale::En);
    let italian = key_set(Locale::It);

    let only_english: Vec<_> = english.difference(&italian).collect();
    let only_italian: Vec<_> = italian.difference(&english).collect();

    assert!(
        only_english.is_empty(),
        "keys missing from it.json: {only_english:?}"
    );
    assert!(
        only_italian.is_empty(),
        "keys missing from en.json: {only_italian:?}"
    );
    assert!(
        english.len() > 100,
        "the catalogue holds the PHP showcase's copy"
    );
}

#[laravel::test]
fn every_key_is_a_flattened_messages_key_with_a_non_empty_text() {
    for locale in Locale::ALL {
        for key in keys(locale) {
            assert!(
                key.starts_with("messages."),
                "{key} is not a flattened messages.* key"
            );
            assert!(
                !translate(locale, key, &[]).trim().is_empty(),
                "{key} is empty in {locale:?}"
            );
        }
    }
}

#[laravel::test]
fn both_locales_use_the_same_placeholders_for_a_key() {
    for key in keys(Locale::En) {
        assert_eq!(
            placeholders(&translate(Locale::En, key, &[])),
            placeholders(&translate(Locale::It, key, &[])),
            "{key} uses different placeholders in en and it"
        );
    }
}

#[laravel::test]
fn placeholders_are_substituted() {
    assert_eq!(
        translate(
            Locale::En,
            "messages.home.card.edition",
            &[("year", "2026")]
        ),
        "Ed. 2026"
    );
    assert_eq!(
        translate(
            Locale::It,
            "messages.nav.position",
            &[("position", "4"), ("total", "9")]
        ),
        "4 di 9"
    );
    assert_eq!(
        translate(
            Locale::En,
            "messages.nav.position",
            &[("position", "4"), ("total", "9")]
        ),
        "4 of 9"
    );
}

#[laravel::test]
fn an_unfilled_placeholder_is_left_as_it_is() {
    assert_eq!(
        translate(Locale::En, "messages.nav.quadro", &[]),
        "Quadro :code"
    );
}

#[laravel::test]
fn a_missing_key_is_returned_as_it_is() {
    assert_eq!(
        translate(Locale::En, "messages.no.such.key", &[]),
        "messages.no.such.key"
    );
}

/// The messages for the framework's built-in rules the forms use. The framework words them in English
/// only, so the translator carries both languages and the forms pass them to the rules.
#[laravel::test]
async fn the_built_in_rules_report_translated_messages() {
    let label = |locale, field: &str| {
        translate(locale, &format!("messages.hero.fields.{field}"), &[]).to_lowercase()
    };
    let rules = |locale| {
        Rules::new()
            .field(
                "first_name",
                [
                    Rule::required().message(validation_message(locale, "required")),
                    Rule::max_length(3).message(validation_message(locale, "max_length")),
                ],
            )
            .field(
                "birth_date",
                [Rule::date().message(validation_message(locale, "date"))],
            )
            .field(
                "gender",
                [Rule::one_of(["M", "F"]).message(validation_message(locale, "one_of"))],
            )
            .label("first_name", label(locale, "first_name"))
            .label("birth_date", label(locale, "birth_date"))
            .label("gender", label(locale, "gender"))
    };
    let errors = async |locale, input: serde_json::Value| {
        let input = serde_json::from_value(input).unwrap();
        let Err(ValidationError::Invalid(errors)) = rules(locale).validate(&input).await else {
            panic!("the input is invalid");
        };
        errors.errors().clone()
    };
    let invalid = json!({ "birth_date": "not a date", "gender": "X" });
    let too_long = json!({ "first_name": "Alessandro", "birth_date": "2000-01-01", "gender": "M" });

    let italian = errors(Locale::It, invalid.clone()).await;
    assert_eq!(italian["first_name"], ["Il campo nome è obbligatorio."]);
    assert_eq!(
        italian["birth_date"],
        ["Il campo data di nascita deve essere una data valida."]
    );
    assert_eq!(
        italian["gender"],
        ["Il valore selezionato per sesso non è valido."]
    );
    assert_eq!(
        errors(Locale::It, too_long.clone()).await["first_name"],
        ["Il campo nome non può superare 3 caratteri."]
    );

    let english = errors(Locale::En, invalid).await;
    assert_eq!(english["first_name"], ["The first name field is required."]);
    assert_eq!(
        english["birth_date"],
        ["The birth date field must be a valid date."]
    );
    assert_eq!(english["gender"], ["The selected gender is invalid."]);
    assert_eq!(
        errors(Locale::En, too_long).await["first_name"],
        ["The first name field must not be greater than 3 characters."]
    );
}
