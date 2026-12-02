//! The showcase's fixed catalogue of nine features, in tour order: the hero
//! tool's three modes, then the Explore playgrounds, then the People
//! directory. The home list and (later) every feature page's Previous/Next
//! rail read this one list, so they always agree on what "next" means. Each
//! entry carries the short quadro code shown as the page's eyebrow.

use serde::Serialize;

/// One feature of the catalogue.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Feature {
    /// A stable identifier, also the middle of the translation keys.
    pub key: &'static str,
    /// The short code echoing a tax-form section, such as `CF·1` or `OM`.
    pub quadro: &'static str,
    /// The page's path and query string.
    pub path: &'static str,
    /// Translation key of the heading.
    pub heading_key: &'static str,
    /// Translation key of the one-line description.
    pub description_key: &'static str,
}

macro_rules! feature {
    ($key:literal, $quadro:literal, $path:literal) => {
        Feature {
            key: $key,
            quadro: $quadro,
            path: $path,
            heading_key: concat!("messages.home.features.", $key, ".heading"),
            description_key: concat!("messages.home.features.", $key, ".description"),
        }
    };
}

/// The nine features, in order.
pub const FEATURES: [Feature; 9] = [
    feature!("calculate", "CF·1", "/"),
    feature!("decode", "CF·2", "/?mode=decode"),
    feature!("person_matching", "CF·3", "/?mode=decode&match=1"),
    feature!("omocodia", "OM", "/explore/omocodia"),
    feature!("repository_swap", "RS", "/explore/repositories"),
    feature!("birth_date_resolver", "BD", "/explore/birth-date-resolver"),
    feature!("birthplace_history", "BH", "/explore/birthplace-history"),
    feature!("validation_rule", "VR", "/explore/validation-rule"),
    feature!("people", "PD", "/people"),
];

/// What a feature page's frame needs: where the page sits in the catalogue
/// and its neighbours, which wrap around at both ends.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Frame {
    /// The page's own feature.
    pub feature: Feature,
    /// The page's 1-based position in the catalogue.
    pub position: usize,
    /// The size of the catalogue.
    pub total: usize,
    /// The feature before this one; the last feature for the first.
    pub prev: Feature,
    /// The feature after this one; the first feature for the last.
    pub next: Feature,
}

/// The frame of the feature with this key.
///
/// # Panics
///
/// When no feature has this key: pages are written against the catalogue.
pub fn frame(key: &str) -> Frame {
    let index = FEATURES
        .iter()
        .position(|feature| feature.key == key)
        .unwrap_or_else(|| panic!("no feature `{key}` in the catalogue"));
    let total = FEATURES.len();

    Frame {
        feature: FEATURES[index],
        position: index + 1,
        total,
        prev: FEATURES[(index + total - 1) % total],
        next: FEATURES[(index + 1) % total],
    }
}
