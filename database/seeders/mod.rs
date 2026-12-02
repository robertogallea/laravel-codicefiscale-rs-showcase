//! The showcase's seeders.

mod people;

#[cfg(feature = "dev-seed")]
pub use people::dev_people;
pub use people::{demo_profiles, people};
