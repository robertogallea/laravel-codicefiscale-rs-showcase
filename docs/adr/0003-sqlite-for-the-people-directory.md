# SQLite for the People directory, `fake` only behind a feature

The Person (record) needs a database, and the showcase runs as a single free container. The app brings its own driver through `laravel-rust`'s `database-sqlite` feature and the adapter's driver-neutral `model` feature (`CodiceFiscaleColumn`). The SQLite file lives in the container and is ephemeral, which is what the spec wants: the directory resets on each deploy and the production seeder (run by the container entrypoint, which the deploy ticket adds) restores the three profiles.

The adapter's `fake` helper is only for the development seeder, so it sits behind the app's own `dev-seed` Cargo feature, which is off in the release build. The tests enable it through a self-referencing dev-dependency, as the crates do, so a plain `cargo test` covers the development seeder. Locally, `cargo run --features dev-seed -- db:seed dev_people` adds the twenty fake rows.

Tests run on in-memory SQLite through the framework's `refresh_database`: every test gets its own migrated database that rolls back when it ends.
