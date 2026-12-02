//! Codice Fiscale Studio · Rust: a Laravel for Rust showcase of the
//! `codicefiscale` and `laravel-codicefiscale` crates.

pub mod birth_date_resolver;
pub mod birthplace_history;
pub mod birthplace_search;
pub mod config;
pub mod features;
pub mod freshness;
pub mod hero;
pub mod layout;
pub mod locale;
pub mod models;
pub mod omocodia;
pub mod people;
pub mod people_create;
pub mod repository_swap;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;
pub mod translator;
pub mod validation_rule;
pub mod web;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_codicefiscale::CodiceFiscaleServiceProvider;

/// The application's name, unless `APP_NAME` says otherwise.
const NAME: &str = "Codice Fiscale Studio · Rust";

/// The application's wiring, shared by the binary and the tests.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_providers(|providers| {
            providers.add(CodiceFiscaleServiceProvider);
        })
        .with_config(|config, env| {
            if env.get::<String>("APP_NAME").is_none() {
                config.app.name = NAME.to_owned();
            }
            config.set(config::Showcase::from_env(env));
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(locale::set_locale);
                web.append(layout::share_layout);
            });
        })
        .with_views(|views, _| {
            views.minijinja(|environment| {
                environment.add_function("t", translator::template_function);
            });
        })
        .with_routing(|routing, _| {
            routing.health("/up");
            routing.web(web::routes);
        })
}
