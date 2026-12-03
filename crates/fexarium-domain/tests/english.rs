//! The program in English. The language belongs to the whole process, so these checks
//! live alone in their own test program, in a single test.

use fexarium_domain::plan::Change;
use fexarium_domain::texts::{self, Language};
use fexarium_domain::version::Version;

#[test]
fn every_kind_of_sentence_follows_the_chosen_language() {
    assert_eq!(texts::language(), Language::Es);
    let spanish = texts::help();
    assert_eq!(texts::nothing_installed(), "No hay apps instaladas");

    texts::set_language(Language::En);
    assert_eq!(texts::nothing_installed(), "No apps are installed");
    assert_eq!(texts::not_installed("a1"), "a1 is not installed");
    assert_eq!(
        texts::apps_still_installed(&["a1", "b2"]),
        "some apps are still installed (a1, b2): uninstall them or run it again with --all"
    );
    assert_eq!(
        texts::progress("a1 1.0.0", 500, Some(1000)),
        "Downloading a1 1.0.0… 50 % (0 kB of 1 kB)"
    );
    assert_eq!(texts::verb::read(), "read");
    let change = Change::Activate {
        id: "a1".into(),
        version: Version::new(1, 0, 0),
    };
    assert_eq!(change.describe(), "Activate a1 1.0.0");
    // The two helps offer the same commands.
    let commands = |help: &str| {
        help.lines()
            .filter(|l| l.starts_with("  fexarium "))
            .count()
    };
    assert!(commands(spanish) >= 12);
    assert_eq!(commands(spanish), commands(texts::help()));

    texts::set_language(Language::Es);
    assert_eq!(change.describe(), "Activar a1 1.0.0");
}
