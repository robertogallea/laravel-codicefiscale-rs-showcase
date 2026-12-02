//! What every page's layout needs besides the locale: the link to the same
//! page on the PHP twin, and the birthplace data's freshness date.

use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use laravel_codicefiscale::CodiceFiscaleConfig;

use crate::config::Showcase;
use crate::{freshness, locale, translator};

/// Shares `twin_url` (the twin's base URL plus this request's path and query)
/// and `data_date` (the footer's date in the visitor's locale, or nothing when
/// no dataset is loaded) with the views of the request.
#[middleware]
pub async fn share_layout(
    showcase: Section<Showcase>,
    dataset: Section<CodiceFiscaleConfig>,
    request: Request,
    next: Next,
) -> Response {
    let target = request
        .uri()
        .path_and_query()
        .map_or("/", |target| target.as_str());
    laravel::view::share(
        "twin_url",
        format!("{}{target}", showcase.twin_url.trim_end_matches('/')),
    );

    let data_date = freshness::latest_source_date(&dataset.dataset_path).map(|date| {
        translator::format_date(locale::of(&request), date.year(), date.month(), date.day())
    });
    laravel::view::share("data_date", data_date);

    next.run(request).await
}
