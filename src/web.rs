//! The web routes.

use laravel::routing::Router;
use laravel::view::{View, data, view};

use crate::features::FEATURES;
use crate::{locale, omocodia};

/// The routes of the `web` middleware group.
pub fn routes(route: &mut Router) {
    route.get("/", home);
    route.get("/locale/{locale}", locale::switch);
    route.get("/explore/omocodia", omocodia::show);
}

/// The home page: the demonstration card and the nine-feature list.
async fn home() -> View {
    view(
        "home",
        data! {
            year => laravel::now().year(),
            features => FEATURES,
        },
    )
}
