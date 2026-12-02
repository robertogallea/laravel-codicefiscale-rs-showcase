//! The web routes.

use laravel::container::Inject;
use laravel::http::{Query, Request};
use laravel::routing::Router;
use laravel::view::View;
use laravel_codicefiscale::BirthPlaces;

use crate::hero::{self, CalculateState, DecodeState, Mode};
use crate::{
    birth_date_resolver, birthplace_history, locale, omocodia, people, people_create,
    repository_swap, validation_rule,
};

/// The routes of the `web` middleware group.
pub fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/locale/{locale}", locale::switch);
    route.get("/birthplaces", hero::birthplaces);
    route.post("/calculate", hero::calculate);
    route.post("/decode/match", hero::match_person);
    route.get("/explore/omocodia", omocodia::show);
    route.get("/people", people::index);
    route.get("/people/create", people_create::show);
    route.post("/people", people_create::store);
    route.get("/people/{id}", people::show);
    route.get("/explore/validation-rule", validation_rule::show);
    route.post("/explore/validation-rule", validation_rule::store);
    route.get("/explore/birthplace-history", birthplace_history::show);
    route.get("/explore/birth-date-resolver", birth_date_resolver::show);
    route.get("/explore/repositories", repository_swap::show);
}

/// The query of the home page: which tab of the hero tool is open and the
/// code Decode shows. A code opens Decode, whatever `mode` says.
#[laravel::query]
struct HomeQuery {
    #[default]
    mode: String,
    cf: Option<String>,
    /// `1` opens the person-matching form beside a decoded code.
    r#match: Option<String>,
}

/// The home page: the demonstration card with the hero tool, and the
/// nine-feature list. An HTMX request for Decode gets only its panel, except
/// when HTMX restores the page from history.
async fn home(
    Query(query): Query<HomeQuery>,
    places: Inject<BirthPlaces>,
    request: Request,
) -> View {
    let mut decode = DecodeState::of(
        query.cf.as_deref().unwrap_or_default(),
        &places,
        locale::of(&request),
    );
    if query.r#match.as_deref() == Some("1") {
        decode = decode.with_matching();
    }
    let mode = if decode.is_empty() {
        Mode::from_query(&query.mode)
    } else {
        Mode::Decode
    };
    let page = hero::page_with_decode(mode, &CalculateState::default(), &decode);

    let htmx = request.header("hx-request").is_some()
        && request.header("hx-history-restore-request").is_none();
    // One URL, two bodies: caches must key on the HTMX header.
    if htmx && mode == Mode::Decode {
        page.fragment("decode_panel")
            .with_header("vary", "hx-request")
    } else {
        page.with_header("vary", "hx-request")
    }
}
