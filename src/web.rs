//! The web routes.

use laravel::http::Query;
use laravel::routing::Router;
use laravel::view::View;

use crate::hero::{self, CalculateState, Mode};
use crate::{locale, omocodia, validation_rule};

/// The routes of the `web` middleware group.
pub fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/locale/{locale}", locale::switch);
    route.get("/birthplaces", hero::birthplaces);
    route.post("/calculate", hero::calculate);
    route.get("/explore/omocodia", omocodia::show);
    route.get("/explore/validation-rule", validation_rule::show);
    route.post("/explore/validation-rule", validation_rule::store);
}

/// The query of the home page: which tab of the hero tool is open.
#[laravel::query]
struct HomeQuery {
    #[default]
    mode: String,
}

/// The home page: the demonstration card with the hero tool, and the
/// nine-feature list.
async fn home(Query(query): Query<HomeQuery>) -> View {
    hero::page(Mode::from_query(&query.mode), &CalculateState::default())
}
