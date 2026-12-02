//! The hero tool on the home page. Its Calculate tab: the birthplace search
//! fragment and the generate form, which builds a `Person` (value object) and
//! runs the `Generator`.
//!
//! Interactive regions are HTMX targets. A handler answers an `HX-Request`
//! with one block of the page and anything else with the whole page, so each
//! state is also reachable by a plain request.

use std::sync::Arc;

use codicefiscale::{
    BirthPlaceCode, BirthPlaceRepository, CodiceFiscale, Gender, Generator, MatchResult, Matcher,
    Parser, PartialPerson, Person, PersonField, Validator,
};
use laravel::container::Inject;
use laravel::http::{Query, Request};
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, Validate, ValidationError};
use laravel::view::{View, data, view};
use laravel_codicefiscale::BirthPlaces;
use serde::{Deserialize, Serialize};

use crate::locale::{self, Locale};
use crate::{birthplace_search, translator};

/// The hero tool's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Generate a code from a person's details.
    Calculate,
    /// Decode an existing code.
    Decode,
}

impl Mode {
    /// The `?mode=` value of the tab; anything but `decode` is Calculate.
    pub fn from_query(value: &str) -> Self {
        if value == "decode" {
            Self::Decode
        } else {
            Self::Calculate
        }
    }

    const fn code(self) -> &'static str {
        match self {
            Self::Calculate => "calculate",
            Self::Decode => "decode",
        }
    }
}

/// What the Calculate form shows: the values in its fields, the error of each
/// field that failed and the code generated from them.
#[derive(Debug, Clone, Serialize)]
pub struct CalculateState {
    first_name: String,
    last_name: String,
    birth_date: String,
    gender: String,
    birth_place_code: String,
    /// What the search box displays for the chosen place.
    birth_place_label: String,
    errors: std::collections::BTreeMap<String, String>,
    code: Option<String>,
}

impl Default for CalculateState {
    fn default() -> Self {
        Self {
            first_name: String::new(),
            last_name: String::new(),
            birth_date: String::new(),
            gender: "M".to_owned(),
            birth_place_code: String::new(),
            birth_place_label: String::new(),
            errors: std::collections::BTreeMap::new(),
            code: None,
        }
    }
}

/// The home page with the hero tool in `mode`, Decode's input empty.
pub fn page(mode: Mode, calculate: &CalculateState) -> View {
    page_with_decode(mode, calculate, &DecodeState::default())
}

/// The home page with the hero tool in `mode`, showing both tabs' state.
pub fn page_with_decode(mode: Mode, calculate: &CalculateState, decode: &DecodeState) -> View {
    view(
        "home",
        data! {
            year => laravel::now().year(),
            features => crate::features::FEATURES,
            mode => mode.code(),
            calculate => calculate,
            decode => decode,
        },
    )
}

/// The submitted Calculate form. Every field is optional so that a missing one
/// is reported by the rules, in the visitor's locale, not by the decoder.
#[derive(Debug, Default, Deserialize, Serialize, Validate)]
struct CalculateForm {
    first_name: Option<String>,
    last_name: Option<String>,
    birth_date: Option<String>,
    gender: Option<String>,
    birth_place_code: Option<String>,
}

/// What a message calls a field: its label in the visitor's locale, lower case.
fn field_label(locale: Locale, field: &str) -> String {
    translator::translate(locale, &format!("messages.hero.fields.{field}"), &[]).to_lowercase()
}

pub(crate) fn rules(locale: Locale) -> Rules {
    let required = || Rule::required().message(translator::validation_message(locale, "required"));
    let name = || {
        [
            required(),
            Rule::max_length(255).message(translator::validation_message(locale, "max_length")),
        ]
    };
    let place_message =
        translator::translate(locale, "messages.hero.fields.birth_place_unresolved", &[]);
    let place_shape = Rule::regex("^[A-Z][0-9]{3}$").expect("a valid pattern");

    let mut rules = Rules::new()
        .field("first_name", name())
        .field("last_name", name())
        .field(
            "birth_date",
            [
                required(),
                Rule::date().message(translator::validation_message(locale, "date")),
            ],
        )
        .field(
            "gender",
            [
                required(),
                Rule::one_of(["M", "F"]).message(translator::validation_message(locale, "one_of")),
            ],
        )
        .field(
            "birth_place_code",
            [
                Rule::required().message(place_message.clone()),
                place_shape.message(place_message),
            ],
        );
    for field in ["first_name", "last_name", "birth_date", "gender"] {
        rules = rules.label(field, field_label(locale, field));
    }
    rules
}

/// The query of the search box's request.
#[laravel::query]
pub struct SearchQuery {
    #[default]
    q: String,
}

/// `GET /birthplaces?q=`: the options of the search box for `q`, as a fragment.
pub async fn birthplaces(Query(search): Query<SearchQuery>, places: Inject<BirthPlaces>) -> View {
    let options = birthplace_search::search(&*places.current(), &search.q);

    view(
        "birthplaces",
        data! { options => options, q => search.q.trim() },
    )
    .fragment("options")
}

/// `POST /calculate`: validates the form and generates the code, replacing any
/// previous result.
pub async fn calculate(places: Inject<BirthPlaces>, request: Request) -> laravel::Result<View> {
    let locale = locale::of(&request);
    let htmx = request.header("hx-request").is_some();
    let form: CalculateForm = request.parse()?;
    let repository: Arc<_> = places.current();

    let text = |value: &Option<String>| value.as_deref().unwrap_or_default().trim().to_owned();
    let mut state = CalculateState {
        first_name: text(&form.first_name),
        last_name: text(&form.last_name),
        birth_date: text(&form.birth_date),
        gender: text(&form.gender),
        birth_place_code: text(&form.birth_place_code),
        ..CalculateState::default()
    };
    state.birth_place_label =
        birthplace_search::label_of(&*repository, &state.birth_place_code).unwrap_or_default();

    let input = serde_json::to_value(&form)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    match rules(locale).validate(&input).await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for (field, messages) in errors.errors() {
                if let Some(first) = messages.first() {
                    state.errors.insert(field.clone(), first.clone());
                }
            }
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    if state.errors.is_empty() {
        match generate(&state) {
            Some(code) => state.code = Some(code),
            None => {
                state.errors.insert(
                    "birth_date".to_owned(),
                    translator::validation_message(locale, "date")
                        .replace(":attribute", &field_label(locale, "birth_date")),
                );
            }
        }
    }

    let failed = !state.errors.is_empty();
    let page = page(Mode::Calculate, &state);
    Ok(if htmx {
        page.fragment("calculate_panel")
    } else if failed {
        page.with_status(422)
    } else {
        page
    })
}

/// The code of the person the form describes; `None` when the date is not one
/// the `Generator` can encode.
fn generate(state: &CalculateState) -> Option<String> {
    let birth_date: Date = state.birth_date.parse().ok()?;
    let birth_place: BirthPlaceCode = state.birth_place_code.parse().ok()?;
    let gender = if state.gender == "F" {
        Gender::Female
    } else {
        Gender::Male
    };
    let person = Person::new(
        state.first_name.clone(),
        state.last_name.clone(),
        birth_date,
        birth_place,
        gender,
    );

    Generator::new()
        .generate(&person)
        .ok()
        .map(|code| code.as_str().to_owned())
}

/// What the Decode tab shows: the input as typed and either the translated
/// errors of an invalid code or the fields of a valid one.
#[derive(Debug, Default, Serialize)]
pub struct DecodeState {
    input: String,
    error: Option<String>,
    result: Option<Decoded>,
    /// The person-matching form, only ever present beside a valid code.
    matching: Option<MatchState>,
}

/// A valid code as the `Parser` reads it.
#[derive(Debug, Serialize)]
struct Decoded {
    code: String,
    /// `male` or `female`, the suffix of the `messages.decode.result.gender_*` keys.
    gender: &'static str,
    birth_date: Option<String>,
    birth_place: Option<String>,
    omocodia: bool,
}

/// What the Decode tab's person-matching form shows: the values in its fields,
/// the error of each field that failed and, once checked, a badge per field.
#[derive(Debug, Default, Serialize)]
pub struct MatchState {
    first_name: String,
    last_name: String,
    birth_date: String,
    /// `M`, `F` or empty for unspecified.
    gender: String,
    birth_place_code: String,
    /// What the search box displays for the chosen place.
    birth_place_label: String,
    errors: std::collections::BTreeMap<String, String>,
    /// `(field, status)` in display order; `None` until a check succeeded.
    badges: Option<Vec<(&'static str, &'static str)>>,
}

/// The submitted person-matching form: the decoded code and the person's
/// fields, each optional because a blank field is skipped.
#[derive(Debug, Default, Deserialize, Serialize, Validate)]
struct MatchForm {
    cf: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    birth_date: Option<String>,
    gender: Option<String>,
    birth_place_code: Option<String>,
    /// What the search box showed, kept when the chosen place is malformed.
    q: Option<String>,
}

/// The order the badges are listed in.
const MATCH_FIELDS: [PersonField; 5] = [
    PersonField::FirstName,
    PersonField::LastName,
    PersonField::BirthDate,
    PersonField::BirthPlace,
    PersonField::Gender,
];

fn status_of(field: PersonField, result: &MatchResult) -> &'static str {
    if result.matched().contains(&field) {
        "matched"
    } else if result.mismatched().contains(&field) {
        "mismatched"
    } else {
        "skipped"
    }
}

/// `POST /decode/match`: decodes the submitted code again and compares it
/// with the person the form describes. The match state is built here and
/// nowhere else, so decoding another code (a GET) never carries badges over.
pub async fn match_person(places: Inject<BirthPlaces>, request: Request) -> laravel::Result<View> {
    let locale = locale::of(&request);
    let htmx = request.header("hx-request").is_some();
    let form: MatchForm = request.parse()?;
    let text = |value: &Option<String>| value.as_deref().unwrap_or_default().trim().to_owned();

    let mut decode = DecodeState::of(&text(&form.cf), &places, locale);
    let mut failed = false;
    if let Some(decoded) = &decode.result {
        let repository: Arc<_> = places.current();
        let mut state = MatchState {
            first_name: text(&form.first_name),
            last_name: text(&form.last_name),
            birth_date: text(&form.birth_date),
            gender: text(&form.gender),
            birth_place_code: text(&form.birth_place_code),
            ..MatchState::default()
        };
        state.birth_place_label =
            birthplace_search::label_of(&*repository, &state.birth_place_code)
                .unwrap_or_else(|| text(&form.q));

        let mut person = PartialPerson::new();
        if !state.first_name.is_empty() {
            person = person.first_name(state.first_name.clone());
        }
        if !state.last_name.is_empty() {
            person = person.last_name(state.last_name.clone());
        }
        // A blank date is skipped, never today.
        if !state.birth_date.is_empty() {
            match state.birth_date.parse::<Date>() {
                Ok(date) => person = person.birth_date(date),
                Err(_) => {
                    state.errors.insert(
                        "birth_date".to_owned(),
                        translator::validation_message(locale, "date")
                            .replace(":attribute", &field_label(locale, "birth_date")),
                    );
                }
            }
        }
        if !state.birth_place_code.is_empty() {
            match state.birth_place_code.parse::<BirthPlaceCode>() {
                Ok(code) => person = person.birth_place(code),
                Err(_) => {
                    state.errors.insert(
                        "birth_place_code".to_owned(),
                        translator::translate(
                            locale,
                            "messages.hero.fields.birth_place_unresolved",
                            &[],
                        ),
                    );
                }
            }
        }
        match state.gender.as_str() {
            "M" => person = person.gender(Gender::Male),
            "F" => person = person.gender(Gender::Female),
            _ => {}
        }

        if state.errors.is_empty() {
            let code: CodiceFiscale = decoded
                .code
                .parse()
                .expect("a code the Validator accepts is well-formed");
            let parser = Parser::new(repository, laravel::now().date());
            let result = Matcher::with_parser(parser).compare(&code, person);
            state.badges = Some(
                MATCH_FIELDS
                    .iter()
                    .map(|field| (field.as_str(), status_of(*field, &result)))
                    .collect(),
            );
        }
        failed = !state.errors.is_empty();
        decode.matching = Some(state);
    }

    let page = page_with_decode(Mode::Decode, &CalculateState::default(), &decode);
    Ok(if htmx {
        page.fragment("decode_panel")
    } else if failed {
        page.with_status(422)
    } else {
        page
    })
}

impl DecodeState {
    /// Whether there is no code to decode.
    pub fn is_empty(&self) -> bool {
        self.input.is_empty()
    }

    /// Opens the person-matching form (the switch on, nothing checked yet),
    /// but only beside a valid code: nothing match-related shows before one.
    pub fn with_matching(mut self) -> Self {
        if self.result.is_some() {
            self.matching = Some(MatchState::default());
        }
        self
    }

    /// Validates `input` against the real repository and, when it is valid,
    /// parses it with the reference date resolved as of today. A blank input
    /// is nothing to show.
    pub fn of(input: &str, places: &BirthPlaces, locale: Locale) -> Self {
        Self::against(input, places.current(), locale)
    }

    /// As [`of`](Self::of), against any repository: the Repository-swap page
    /// decodes through the Demo repository with the same error presentation.
    pub fn against(input: &str, repository: Arc<dyn BirthPlaceRepository>, locale: Locale) -> Self {
        let mut state = Self {
            input: input.trim().to_owned(),
            ..Self::default()
        };
        if state.input.is_empty() {
            return state;
        }

        let parser = Parser::new(repository, laravel::now().date());
        let validator = Validator::with_parser(parser);
        let result = validator.validate(&state.input);
        if !result.is_valid() {
            state.error = Some(
                result
                    .errors()
                    .iter()
                    .map(|error| {
                        translator::translate(
                            locale,
                            &format!("messages.decode.errors.{}", error.as_str()),
                            &[],
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            return state;
        }

        let code: CodiceFiscale = state
            .input
            .parse()
            .expect("a code the Validator accepts is well-formed");
        let parsed = validator.parser().parse(&code);
        state.result = Some(Decoded {
            code: code.as_str().to_owned(),
            gender: if parsed.gender() == Gender::Female {
                "female"
            } else {
                "male"
            },
            birth_date: parsed.birth_date().map(|date| date.to_string()),
            birth_place: parsed.birth_place().map(|place| place.name().to_owned()),
            omocodia: parsed.is_omocodia(),
        });
        state
    }
}
