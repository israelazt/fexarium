//! Fakes of the ports, for the tests of this crate. They share one pretend machine (the
//! [`World`]): what one writes the others see. It records every change and can be told
//! to fail at the n-th one.

mod disk;
mod publish;
mod rig;
mod system;
#[cfg(test)]
mod tests;
mod web;
mod world;

pub use disk::{FakeFiles, FakeLinks};
pub use publish::{program, Fixture};
pub use rig::Rig;
pub use system::{FakeClock, FakeMachine, FakeNotices, FakePrograms, FakeUserPath};
pub use web::{fake_sha_hex, FakeWeb};
pub use world::{Node, Shared};
