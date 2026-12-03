//! Fakes of the ports, for the tests of this crate. They share one pretend machine (the
//! [`World`]): what one writes the others see. It records every change and can be told
//! to fail at the n-th one.

mod disk;
mod rig;
mod system;
#[cfg(test)]
mod tests;
mod web;
mod world;

pub use disk::{FakeFiles, FakeLinks};
pub use rig::Rig;
pub use system::{FakeClock, FakeMachine, FakeNotices, FakePrograms, FakeUserPath};
pub use web::FakeWeb;
pub use world::Shared;
