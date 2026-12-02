//! The People directory's write side at `/people/create` (form) and
//! `POST /people` (create).
//!
//! The codice fiscale is validated against its siblings with one
//! `CodiceFiscaleMatchRule` entry per field, and the rules carry the visitor's
//! locale (the rule's locale is part of the rules, not a request property, so
//! they are built per request). Creation is limited to five per client address
//! per 600 s, counting only the creations that succeed.

use std::collections::BTreeMap;

use laravel::container::Inject;
use laravel::http::{IntoResponse, Redirect, Request, Response};
use laravel::model::create;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidationError};
use laravel::view::{View, data, view};
use laravel_codicefiscale::{
    BirthPlaces, CodiceFiscaleColumn, CodiceFiscaleMatchRule, CodiceFiscaleRule,
    Locale as RuleLocale,
};
use serde::Serialize;

use crate::locale::{self, Locale};
use crate::models::Person;
use crate::{birthplace_search, features, hero, translator};

/// Successful creations allowed per client address within [`WINDOW_SECONDS`].
const ATTEMPTS: u32 = 5;
const WINDOW_SECONDS: i64 = 600;

/// The fields of the form, in display order.
const FIELDS: [&str; 6] = [
    "first_name",
    "last_name",
    "birth_date",
    "gender",
    "birth_place_code",
    "codice_fiscale",
];

/// What the create form shows: the values in its fields, the messages of each
/// field that failed and, when the address is over its limit, the notice.
#[derive(Serialize)]
struct FormState {
    values: BTreeMap<&'static str, String>,
    /// What the search box displays for the chosen place.
    birth_place_label: String,
    errors: BTreeMap<String, Vec<String>>,
    rate_limited: bool,
}

impl Default for FormState {
    fn default() -> Self {
        Self {
            values: FIELDS
                .into_iter()
                .map(|field| (field, String::new()))
                .chain([("gender", "M".to_owned())])
                .collect(),
            birth_place_label: String::new(),
            errors: BTreeMap::new(),
            rate_limited: false,
        }
    }
}

fn page(form: &FormState) -> View {
    view(
        "people.create",
        data! { frame => features::frame("people"), form => form },
    )
}

/// `GET /people/create`.
pub async fn show() -> View {
    page(&FormState::default())
}

fn rule_locale(locale: Locale) -> RuleLocale {
    match locale {
        Locale::En => RuleLocale::En,
        Locale::It => RuleLocale::It,
    }
}

/// Calculate's rules for the personal fields, plus the codice fiscale's: it is
/// required, well formed, matches each sibling field and is not stored yet.
fn rules(locale: Locale) -> Rules {
    let rule_locale = rule_locale(locale);
    let taken = translator::translate(locale, "messages.people.fields.codice_fiscale_taken", &[]);

    hero::rules(locale)
        .field(
            "codice_fiscale",
            [
                Rule::required().message(translator::validation_message(locale, "required")),
                Rule::custom(CodiceFiscaleRule::new().locale(rule_locale)),
                Rule::custom(CodiceFiscaleMatchRule::first_name("first_name").locale(rule_locale)),
                Rule::custom(CodiceFiscaleMatchRule::last_name("last_name").locale(rule_locale)),
                Rule::custom(CodiceFiscaleMatchRule::birth_date("birth_date").locale(rule_locale)),
                Rule::custom(
                    CodiceFiscaleMatchRule::birth_place("birth_place_code").locale(rule_locale),
                ),
                Rule::custom(CodiceFiscaleMatchRule::gender("gender").locale(rule_locale)),
                Rule::from(Rule::unique_in::<String>("people", "codice_fiscale").message(taken)),
            ],
        )
        .label(
            "codice_fiscale",
            translator::translate(locale, "messages.people.fields.codice_fiscale", &[])
                .to_lowercase(),
        )
}

/// The rate limit key of a client address.
fn limit_key(request: &Request) -> String {
    format!("people-create:{}", request.ip())
}

fn limit() -> Limit {
    Limit::per(ATTEMPTS, WINDOW_SECONDS.seconds())
}

/// `POST /people`: validates, checks the rate limit, stores the person and
/// redirects to their page. An invalid form is shown again with its messages
/// (`422`); a creation over the limit is not stored (`429`).
pub async fn store(places: Inject<BirthPlaces>, request: Request) -> laravel::Result<Response> {
    let locale = locale::of(&request);
    // A blank field arrives as null, so every value is optional.
    let fields: BTreeMap<String, Option<String>> = request.parse()?;

    let mut state = FormState::default();
    for field in FIELDS {
        let value = fields
            .get(field)
            .and_then(Option::as_deref)
            .map_or("", str::trim);
        // The code is compared, stored and checked for uniqueness in its
        // canonical form (trimmed, uppercased).
        let value = if field == "codice_fiscale" {
            value.to_ascii_uppercase()
        } else {
            value.to_owned()
        };
        state.values.insert(field, value);
    }
    state.birth_place_label =
        birthplace_search::label_of(&*places.current(), &state.values["birth_place_code"])
            .unwrap_or_default();

    let input = serde_json::to_value(&state.values)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    match rules(locale).validate(&input).await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            state.errors = errors
                .errors()
                .iter()
                .map(|(field, messages)| (field.clone(), messages.clone()))
                .collect();
            return Ok(page(&state).with_status(422).into_response());
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    // Only a creation that succeeds counts, so the limit is checked here and
    // hit after the row is stored.
    let key = limit_key(&request);
    if rate_limit::check(&key, limit()).await?.is_err() {
        state.rate_limited = true;
        return Ok(page(&state).with_status(429).into_response());
    }

    let person = create!(Person {
        first_name: state.values["first_name"].clone(),
        last_name: state.values["last_name"].clone(),
        codice_fiscale: state.values["codice_fiscale"].parse::<CodiceFiscaleColumn>()?,
    })
    .await?;
    rate_limit::hit(&key, limit()).await?;

    Ok(Redirect::to(format!("/people/{}", person.id)).into_response())
}
