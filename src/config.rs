//! The showcase's own configuration section.

use laravel::config::Section;

/// Settings of the app itself, read from the environment.
#[derive(Debug, Clone, Section)]
pub struct Showcase {
    /// The base URL of the PHP showcase, the twin the header links to at the
    /// same path.
    #[env(
        "SHOWCASE_TWIN_URL",
        default = "https://laravel-codicefiscale-showcase.onrender.com"
    )]
    pub twin_url: String,
}
