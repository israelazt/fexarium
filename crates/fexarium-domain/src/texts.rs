//! What the user reads, in Latin American Spanish and in English. One place for each
//! sentence, with both languages side by side; the ones that carry a value take it.

/// Sentences without a value: `name => "español", "English";`.
macro_rules! words {
    ($($name:ident => $es:expr, $en:expr;)*) => {$(
        pub fn $name() -> &'static str {
            $crate::texts::say($es, $en)
        }
    )*};
}

/// Sentences with values, written inside the braces of both languages.
macro_rules! phrases {
    ($($name:ident($($arg:ident: $kind:ty),+) => $es:literal, $en:literal;)*) => {$(
        pub fn $name($($arg: $kind),+) -> String {
            match $crate::texts::language() {
                $crate::texts::Language::Es => format!($es),
                $crate::texts::Language::En => format!($en),
            }
        }
    )*};
}

mod contract;
mod language;
mod orders;
mod screen;
mod system;
mod work;

pub use contract::*;
pub use language::{language, set_language, Language};
pub use orders::*;
pub use screen::*;
pub use system::*;
pub use work::*;

pub(crate) use language::say;
