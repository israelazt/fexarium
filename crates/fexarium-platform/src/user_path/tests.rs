//! Only in a scratch branch of HKCU, removed whatever happens. Nothing is announced.

use windows::core::PCWSTR;
use windows::Win32::System::Registry::{RegDeleteKeyW, RegDeleteTreeW, HKEY_CURRENT_USER};

use super::*;

const BRANCH: &str = r"Software\FexariumTest";

fn forget(subkey: &str) {
    let (own, branch) = (wide(subkey), wide(BRANCH));
    // SAFETY: both names are terminated; the second call only removes an empty key.
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(own.as_ptr()));
        let _ = RegDeleteKeyW(HKEY_CURRENT_USER, PCWSTR(branch.as_ptr()));
    }
}

#[test]
fn a_value_is_written_back_with_its_type_byte_for_byte() {
    let subkey = format!(r"{BRANCH}\{}-path", std::process::id());
    let path = RegistryUserPath::scratch(&subkey, "Path");
    let long = "x".repeat(5000);
    let texts = ["", "a;;b;", r"%SystemRoot%\ñ;b", long.as_str()];
    let before = path.read();
    let mut seen = Vec::new();
    for text in texts {
        for expand in [true, false] {
            let value = PathValue {
                expand,
                text: text.to_string(),
            };
            let read = path.write(&value).and_then(|()| path.read());
            seen.push((value, read));
        }
    }
    let announced = path.announce();
    forget(&subkey);
    assert_eq!(before, Ok(None));
    assert_eq!(announced, Ok(()));
    for (written, read) in seen {
        assert_eq!(read, Ok(Some(written)));
    }
    assert_eq!(path.read(), Ok(None));
}
