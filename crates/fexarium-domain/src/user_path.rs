//! The rules of the `PATH` of the user: only our entry is added or taken away, and the
//! rest stays character by character.

/// The value of the registry: its type and its text, not expanded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathValue {
    /// `REG_EXPAND_SZ`; otherwise `REG_SZ`.
    pub expand: bool,
    pub text: String,
}

/// Our folder, as it is written with variables and as it reads without them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathEntry {
    pub text: String,
    pub expanded: String,
}

/// An entry compared as Windows would: without case, quotes or a final `\`.
fn normalized(entry: &str) -> String {
    let entry = entry.trim();
    let entry = entry
        .strip_prefix('"')
        .and_then(|e| e.strip_suffix('"'))
        .unwrap_or(entry);
    entry.trim_end_matches('\\').to_lowercase()
}

impl PathEntry {
    fn is(&self, segment: &str) -> bool {
        let segment = normalized(segment);
        !segment.is_empty()
            && (segment == normalized(&self.text) || segment == normalized(&self.expanded))
    }
}

/// Whether the value already has our folder, in either form.
pub fn has_entry(current: Option<&PathValue>, entry: &PathEntry) -> bool {
    current.is_some_and(|value| value.text.split(';').any(|s| entry.is(s)))
}

/// The value with our entry at the end; `None` when it is there already. A value that
/// ended in `;` still does, so taking the entry away gives back the same text.
pub fn path_with(current: Option<&PathValue>, entry: &PathEntry) -> Option<PathValue> {
    if has_entry(current, entry) {
        return None;
    }
    let Some(value) = current else {
        return Some(PathValue {
            expand: true,
            text: entry.text.clone(),
        });
    };
    // A `REG_SZ` value does not expand variables.
    let written = if !value.expand && entry.text.contains('%') {
        &entry.expanded
    } else {
        &entry.text
    };
    let old = &value.text;
    let text = if old.is_empty() {
        written.clone()
    } else if old.ends_with(';') {
        format!("{old}{written};")
    } else {
        format!("{old};{written}")
    };
    Some(PathValue {
        expand: value.expand,
        text,
    })
}

/// The value without any appearance of our entry; `None` when there is none.
pub fn path_without(current: Option<&PathValue>, entry: &PathEntry) -> Option<PathValue> {
    if !has_entry(current, entry) {
        return None;
    }
    let value = current?;
    let kept: Vec<&str> = value.text.split(';').filter(|s| !entry.is(s)).collect();
    Some(PathValue {
        expand: value.expand,
        text: kept.join(";"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const OURS: &str = r"%LOCALAPPDATA%\Fexarium\bin";
    const EXPANDED: &str = r"C:\Users\u\AppData\Local\Fexarium\bin";

    fn entry() -> PathEntry {
        PathEntry {
            text: OURS.into(),
            expanded: EXPANDED.into(),
        }
    }

    fn value(text: &str) -> PathValue {
        PathValue {
            expand: true,
            text: text.into(),
        }
    }

    fn without(text: &str) -> Option<String> {
        path_without(Some(&value(text)), &entry()).map(|v| v.text)
    }

    #[test]
    fn removing_our_entry_leaves_the_rest_byte_for_byte() {
        let cases = [
            (format!(r"a;;b;{OURS}\;c "), "a;;b;c "),
            (format!("{OURS};a"), "a"),
            (format!("a;{OURS}"), "a"),
            (OURS.to_string(), ""),
            (format!("a; \"{}\" ;b", OURS.to_uppercase()), "a;b"),
            (format!("a;{EXPANDED};b;{OURS}"), "a;b"),
            (format!(" a ;;{OURS};;"), " a ;;;"),
            (
                format!(r"{OURS}x;{OURS}\sub;{OURS}"),
                r"%LOCALAPPDATA%\Fexarium\binx;%LOCALAPPDATA%\Fexarium\bin\sub",
            ),
        ];
        for (before, after) in cases {
            assert_eq!(without(&before).as_deref(), Some(after), "{before}");
        }
        assert_eq!(without("a;b"), None);
    }

    #[test]
    fn adding_and_removing_gives_back_the_same_text() {
        for original in ["", ";", "a", "a;", "a;;", "a;;b ", r"C:\x y\;%X%"] {
            let added = path_with(Some(&value(original)), &entry()).unwrap();
            assert!(has_entry(Some(&added), &entry()), "{original}");
            assert_eq!(
                without(&added.text).as_deref(),
                Some(original),
                "{original}"
            );
        }
    }

    #[test]
    fn adding_twice_changes_nothing() {
        let once = path_with(Some(&value("a")), &entry()).unwrap();
        assert_eq!(once.text, format!("a;{OURS}"));
        assert_eq!(path_with(Some(&once), &entry()), None);
        assert_eq!(path_with(Some(&value(EXPANDED)), &entry()), None);
    }

    #[test]
    fn a_missing_value_is_created_expandable_and_a_plain_one_gets_the_expanded_form() {
        assert_eq!(path_with(None, &entry()), Some(value(OURS)));
        let plain = PathValue {
            expand: false,
            text: "a".into(),
        };
        let added = path_with(Some(&plain), &entry()).unwrap();
        assert_eq!((added.expand, added.text), (false, format!("a;{EXPANDED}")));
    }
}
