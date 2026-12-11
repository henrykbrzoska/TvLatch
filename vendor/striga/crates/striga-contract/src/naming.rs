//! Naming: case conversions, pluralisation for table names and identifier
//! validation.
//!
//! All in one place, because the resource name `Device` spreads over a dozen
//! artifacts (`devices`, `device.rs`, `DeviceStore`, `devices-list`,
//! `device.create`) and every one of them has to derive it the same way.

use heck::{ToKebabCase, ToLowerCamelCase, ToPascalCase, ToSnakeCase};

pub fn to_snake(s: &str) -> String {
    s.to_snake_case()
}

pub fn to_pascal(s: &str) -> String {
    s.to_pascal_case()
}

pub fn to_camel(s: &str) -> String {
    s.to_lower_camel_case()
}

pub fn to_kebab(s: &str) -> String {
    s.to_kebab_case()
}

pub fn to_screaming_snake(s: &str) -> String {
    s.to_snake_case().to_uppercase()
}

/// Plural form for table names and routes.
///
/// There is deliberately no exception dictionary here: when the default form
/// does not fit, the resource declares `table = "…"` explicitly — a shorter
/// path than guessing whether `person` means `persons` or `people`.
pub fn pluralize(s: &str) -> String {
    let lower = s.to_snake_case();
    if lower.is_empty() {
        return lower;
    }

    let ends_with = |suffix: &str| lower.ends_with(suffix);

    // Sibilants: bus → buses, box → boxes, dish → dishes, church → churches.
    if ends_with("s") || ends_with("x") || ends_with("z") || ends_with("sh") || ends_with("ch") {
        return format!("{lower}es");
    }

    // city → cities, but day → days (a vowel in front of the `y`).
    if let Some(stem) = lower.strip_suffix('y') {
        let vowel_before = stem
            .chars()
            .next_back()
            .is_some_and(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'));
        if !vowel_before {
            return format!("{stem}ies");
        }
    }

    format!("{lower}s")
}

/// Whether the text is a valid snake_case identifier (field, command, table).
pub fn is_snake_ident(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let mut chars = s.chars();
    let first = chars.next().expect("non-empty");
    if !(first.is_ascii_lowercase() || first == '_') {
        return false;
    }
    s.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Whether the text is a valid PascalCase identifier (resource, event).
pub fn is_pascal_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) if first.is_ascii_uppercase() => {}
        _ => return false,
    }
    s.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Words reserved by Rust, which a generator cannot emit as a field name
/// without the `r#` prefix.
const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while",
];

/// A field name safe to paste into Rust code.
///
/// `type:string` is sensible in a domain and illegal in Rust — a raw
/// identifier settles that without forcing the contract's author into a
/// compromise.
pub fn rust_ident(name: &str) -> String {
    if RUST_KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("Device", "devices")]
    #[case("Note", "notes")]
    #[case("Address", "addresses")]
    #[case("Box", "boxes")]
    #[case("Dish", "dishes")]
    #[case("Church", "churches")]
    #[case("City", "cities")]
    #[case("Day", "days")]
    #[case("WorkspaceMember", "workspace_members")]
    fn pluralizes_table_names(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(pluralize(input), expected);
    }

    #[rstest]
    #[case("name", true)]
    #[case("created_at", true)]
    #[case("_internal", true)]
    #[case("field2", true)]
    #[case("Name", false)]
    #[case("my-field", false)]
    #[case("2field", false)]
    #[case("", false)]
    fn validates_snake_case(#[case] input: &str, #[case] expected: bool) {
        assert_eq!(is_snake_ident(input), expected);
    }

    #[rstest]
    #[case("Device", true)]
    #[case("WorkspaceMember", true)]
    #[case("device", false)]
    #[case("Device_Name", false)]
    #[case("", false)]
    fn validates_pascal_case(#[case] input: &str, #[case] expected: bool) {
        assert_eq!(is_pascal_ident(input), expected);
    }

    #[test]
    fn escapes_rust_keywords() {
        assert_eq!(rust_ident("type"), "r#type");
        assert_eq!(rust_ident("name"), "name");
    }
}
