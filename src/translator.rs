//! The in-app translator. Laravel for Rust has no i18n, so each locale is one
//! JSON file under `resources/lang`, keyed by the PHP showcase's `messages.*`
//! keys flattened with dots, which lets the copy port directly. Messages use
//! `:placeholder` substitution, as in Laravel.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use laravel::view::minijinja::{self, State, Value, value::Kwargs};

use crate::locale::Locale;

type Catalogue = BTreeMap<String, String>;

static EN: LazyLock<Catalogue> = LazyLock::new(|| load(include_str!("../resources/lang/en.json")));
static IT: LazyLock<Catalogue> = LazyLock::new(|| load(include_str!("../resources/lang/it.json")));

fn load(json: &str) -> Catalogue {
    serde_json::from_str(json).expect("a language file is a flat JSON object of strings")
}

fn catalogue(locale: Locale) -> &'static Catalogue {
    match locale {
        Locale::En => &EN,
        Locale::It => &IT,
    }
}

/// Every key the locale defines, in order.
pub fn keys(locale: Locale) -> impl Iterator<Item = &'static str> {
    catalogue(locale).keys().map(String::as_str)
}

/// The message for `key` in `locale`, with each `:name` of `replacements`
/// replaced by its value. A key the locale lacks is returned as it is, so a
/// missing translation shows up on the page instead of hiding.
pub fn translate(locale: Locale, key: &str, replacements: &[(&str, &str)]) -> String {
    let Some(message) = catalogue(locale).get(key) else {
        return key.to_owned();
    };

    let mut out = String::with_capacity(message.len());
    let mut rest = message.as_str();
    while let Some(at) = rest.find(':') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let name_len = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let name = &after[..name_len];
        match replacements.iter().find(|(wanted, _)| *wanted == name) {
            Some((_, value)) if !name.is_empty() => {
                out.push_str(value);
                rest = &after[name_len..];
            }
            _ => {
                out.push(':');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The message template for a built-in validation rule (`required`, `date`,
/// `max_length`, `one_of`) in `locale`, to pass to `Rule::message`. The
/// framework words its built-in rules in English only and has no request
/// locale, so a form builds its rules with the visitor's locale. The template
/// keeps the framework's own placeholders (`:attribute`, `:max`), which it
/// fills in.
pub fn validation_message(locale: Locale, rule: &str) -> String {
    translate(locale, &format!("messages.validation.{rule}"), &[])
}

/// A date as the locale writes it in the footer: `15 Jan 2026`, `15 gen 2026`.
pub fn format_date(locale: Locale, year: i16, month: i8, day: i8) -> String {
    let month = translate(locale, &format!("messages.date.month.{month}"), &[]);
    translate(
        locale,
        "messages.date.format",
        &[
            ("day", &day.to_string()),
            ("month", &month),
            ("year", &year.to_string()),
        ],
    )
}

/// The `t(key, name=value, ...)` template function.
pub(crate) fn template_function(
    state: &State,
    key: &str,
    replacements: Kwargs,
) -> Result<String, minijinja::Error> {
    let locale = state
        .lookup("locale")
        .and_then(|value| value.as_str().and_then(Locale::from_code))
        .unwrap_or_default();

    let mut values = Vec::new();
    for name in replacements.args() {
        let value: Value = replacements.get(name)?;
        values.push((name.to_owned(), value.to_string()));
    }
    let pairs: Vec<(&str, &str)> = values
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();

    Ok(translate(locale, key, &pairs))
}
