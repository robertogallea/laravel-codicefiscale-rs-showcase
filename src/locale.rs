//! The visitor's locale: stored in the session, read by a middleware that
//! shares it with every view, and switched by `GET /locale/{en|it}`.

use laravel::http::{Next, Redirect, Request, Response, middleware};
use laravel::routing::Params;
use laravel::session::Session;
use serde::Serialize;

/// The session key holding the visitor's locale.
const SESSION_KEY: &str = "locale";

/// A locale the showcase is offered in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    /// English, the default.
    #[default]
    En,
    /// Italian.
    It,
}

impl Locale {
    /// Every supported locale, in the order the switch lists them.
    pub const ALL: [Self; 2] = [Self::En, Self::It];

    /// The locale's code, as used in URLs, the session and the `lang` attribute.
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::It => "it",
        }
    }

    /// The locale with this code, if it is supported.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|locale| locale.code() == code)
    }
}

/// The locale stored in the request's session: `en` when there is none or it
/// is not supported.
pub fn of(request: &Request) -> Locale {
    request
        .session()
        .ok()
        .and_then(|session| session.get::<String>(SESSION_KEY))
        .and_then(|code| Locale::from_code(&code))
        .unwrap_or_default()
}

/// Shares the visitor's locale with the views of the request.
#[middleware]
pub async fn set_locale(request: Request, next: Next) -> Response {
    laravel::view::share("locale", of(&request));

    next.run(request).await
}

/// `GET /locale/{locale}`: stores the locale and redirects back, `404` for
/// anything but a supported locale.
pub async fn switch(Params(code): Params<String>, session: Session) -> laravel::Result<Redirect> {
    let locale = Locale::from_code(&code).ok_or_else(|| laravel::abort(404))?;
    session.put(SESSION_KEY, locale);

    Ok(Redirect::back())
}
