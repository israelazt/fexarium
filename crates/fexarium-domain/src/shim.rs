//! The rules of the shim (decision D8): what kind of program it stands for and what its
//! `.shim` file says.

use serde::{Deserialize, Serialize};

/// The subsystem of a program: whether a terminal waits for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subsystem {
    #[default]
    Console,
    Window,
}
