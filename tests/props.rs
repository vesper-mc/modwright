use modwright::props::{PropsFile, split_lines_with_endings};

#[test]
fn roundtrip_preserves_comments_blank_lines_and_crlf() {
    let input = "# header\r\n\r\nmod.id=demo\r\nmod.version = 1.0.0\r\n! note\r\n";
    let props = PropsFile::parse(input);
    assert_eq!(props.get("mod.id"), Some("demo"));
    assert_eq!(props.get("mod.version"), Some("1.0.0"));
    assert_eq!(props.render(), input);
}

#[test]
fn parses_colon_and_escaped_separators() {
    let input = "a: value\nb\\=key=real\n";
    let props = PropsFile::parse(input);
    assert_eq!(props.get("a"), Some("value"));
    assert_eq!(props.get("b\\=key"), Some("real"));
    assert_eq!(props.render(), input);
}

#[test]
fn set_updates_in_place_and_appends_new_keys() {
    let input = "# id\nmod.id=demo\nmod.version=0.1.0\n";
    let mut props = PropsFile::parse(input);
    props.set("mod.version", "0.2.0");
    props.set("mc.active", "26.4");
    assert_eq!(
        props.render(),
        "# id\nmod.id=demo\nmod.version=0.2.0\nmc.active=26.4\n"
    );
}

#[test]
fn set_adds_missing_trailing_newline_before_append() {
    let mut props = PropsFile::parse("a=1");
    props.set("b", "2");
    assert_eq!(props.render(), "a=1\nb=2\n");
}

#[test]
fn remove_deletes_matching_entries() {
    let mut props = PropsFile::parse("a=1\nb=2\nc=3\n");
    assert!(props.remove("b"));
    assert!(!props.remove("missing"));
    assert_eq!(props.render(), "a=1\nc=3\n");
}

#[test]
fn split_lines_preserves_mixed_line_endings() {
    let lines: Vec<(&str, &str)> = split_lines_with_endings("one\r\ntwo\nthree\rfour").collect();
    assert_eq!(
        lines,
        vec![
            ("one", "\r\n"),
            ("two", "\n"),
            ("three", "\r"),
            ("four", "")
        ]
    );
}
