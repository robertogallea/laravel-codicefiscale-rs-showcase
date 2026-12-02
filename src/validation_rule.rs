//! The validation rule page at `/explore/validation-rule`: the one page that
//! validates a codice fiscale through the framework's input validation with
//! `CodiceFiscaleRule`, rather than calling the domain `Validator`.
//!
//! The rule's messages follow the visitor's locale, not `CODICEFISCALE_LOCALE`.
//! The locale is part of an input type's rules, so there is one input type per
//! language and the handler picks one. The framework's own `required` message
//! is English only, so the Italian type gives it the text of `messages.validation.required`
//! (the derive takes a literal, not a lookup).

use laravel::http::{Redirect, Request};
use laravel::session::Session;
use laravel::validation::Rule;
use laravel::view::{View, data, view};
use laravel_codicefiscale::{CodiceFiscaleRule, Locale as RuleLocale};

use crate::features;
use crate::locale::{self, Locale};

/// The session key of the success flash: the code that passed.
const FLASH_KEY: &str = "validated_code";

#[laravel::input]
#[validate(anyone)]
struct EnglishForm {
    #[validate(
        required,
        CodiceFiscaleRule::new().locale(RuleLocale::En)
    )]
    codice_fiscale: String,
}

#[laravel::input]
#[validate(anyone)]
struct ItalianForm {
    #[validate(
        Rule::required().message("Il campo :attribute è obbligatorio."),
        CodiceFiscaleRule::new().locale(RuleLocale::It)
    )]
    codice_fiscale: String,
}

/// `GET /explore/validation-rule`.
pub async fn show(session: Session) -> View {
    view(
        "explore.validation_rule",
        data! {
            frame => features::frame("validation_rule"),
            validated_code => session.get::<String>(FLASH_KEY),
        },
    )
}

/// `POST /explore/validation-rule`: an invalid code redirects back with the
/// rule's message and the input; a valid one redirects back with a flash.
pub async fn store(session: Session, request: Request) -> laravel::Result<Redirect> {
    let code = match locale::of(&request) {
        Locale::En => request.validate::<EnglishForm>().await?.codice_fiscale,
        Locale::It => request.validate::<ItalianForm>().await?.codice_fiscale,
    };
    session.flash(FLASH_KEY, code);

    Ok(Redirect::back())
}
