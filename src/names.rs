use semver::Version;

use crate::error::{AppError, AppResult};

const JAVA_KEYWORDS: &[&str] = &[
    "abstract",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "false",
    "final",
    "finally",
    "float",
    "for",
    "goto",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "true",
    "try",
    "void",
    "volatile",
    "while",
    "_",
];

pub fn derive_mod_id(name: &str) -> String {
    let id: String = name
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    if id.is_empty() {
        "mymod".to_string()
    } else if id.starts_with(|ch: char| ch.is_ascii_digit()) {
        format!("mod_{id}")
    } else {
        id
    }
}

pub fn validate_mod_id(id: &str) -> AppResult<()> {
    let bytes = id.as_bytes();
    if bytes.len() < 2 || bytes.len() > 64 {
        return Err(AppError::user(format!(
            "Invalid mod ID '{id}': length must be between 2 and 64 characters."
        )));
    }

    if !bytes[0].is_ascii_lowercase() {
        return Err(AppError::user(format!(
            "Invalid mod ID '{id}': must start with a lowercase ASCII letter."
        )));
    }

    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
    {
        return Err(AppError::user(format!(
            "Invalid mod ID '{id}': may only contain lowercase letters, digits, and underscores."
        )));
    }

    Ok(())
}

pub fn derive_author_slug(author: &str) -> String {
    let slug: String = author
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    if slug.is_empty() || slug.starts_with(|ch: char| ch.is_ascii_digit()) {
        "author".to_string()
    } else if is_java_keyword(&slug) {
        format!("{slug}dev")
    } else {
        slug
    }
}

pub fn derive_class_name(name: &str) -> String {
    let mut out = String::new();
    for word in name.split(|ch: char| !ch.is_ascii_alphanumeric()) {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.extend(chars);
        }
    }

    if out.is_empty() {
        "MyMod".to_string()
    } else if out.starts_with(|ch: char| ch.is_ascii_digit()) {
        format!("Mod{out}")
    } else {
        out
    }
}

pub fn is_java_keyword(segment: &str) -> bool {
    JAVA_KEYWORDS.contains(&segment)
}

pub fn validate_java_package(package: &str) -> AppResult<()> {
    if package.is_empty() {
        return Err(AppError::user("Java package cannot be empty."));
    }

    for segment in package.split('.') {
        validate_java_identifier(segment, "Java package segment")?;
    }

    Ok(())
}

pub fn validate_semver(version: &str) -> AppResult<Version> {
    Version::parse(version)
        .map_err(|err| AppError::user(format!("Invalid SemVer version '{version}': {err}")))
}

pub fn package_to_path(package: &str) -> String {
    package.replace('.', "/")
}

pub fn normalize_mixin_name(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::user("Mixin name cannot be empty."));
    }

    validate_java_identifier(trimmed, "mixin name")?;
    if trimmed.ends_with("Mixin") {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("{trimmed}Mixin"))
    }
}

pub fn validate_java_fqcn(fqcn: &str) -> AppResult<&str> {
    let trimmed = fqcn.trim();
    if !trimmed.contains('.') {
        return Err(AppError::user(format!(
            "Invalid target class '{trimmed}': must be a fully-qualified Java class name."
        )));
    }

    let mut simple = "";
    for segment in trimmed.split('.') {
        validate_java_identifier(segment, "target class segment")?;
        simple = segment;
    }

    Ok(simple)
}

fn validate_java_identifier(segment: &str, kind: &str) -> AppResult<()> {
    let mut chars = segment.chars();
    let Some(first) = chars.next() else {
        return Err(AppError::user(format!(
            "Invalid {kind}: contains an empty segment."
        )));
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return Err(AppError::user(format!(
            "Invalid {kind} '{segment}': must start with a letter or underscore."
        )));
    }

    if !chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
        return Err(AppError::user(format!(
            "Invalid {kind} '{segment}': contains invalid characters."
        )));
    }

    if is_java_keyword(segment) {
        return Err(AppError::user(format!(
            "Invalid {kind} '{segment}': is a reserved Java keyword."
        )));
    }

    Ok(())
}
