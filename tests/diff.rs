use modwright::diff::unified_diff;

#[test]
fn identical_strings_return_none() {
    assert_eq!(unified_diff("a.txt", "one\ntwo\n", "one\ntwo\n", 3), None);
}

#[test]
fn single_hunk_includes_context_lines() {
    let old = "line1\nline2\nline3\nline4\nline5\n";
    let new = "line1\nline2\nchanged\nline4\nline5\n";
    let diff = unified_diff("build.gradle.kts", old, new, 1).unwrap();
    let expected = "\
--- a/build.gradle.kts
+++ b/build.gradle.kts
@@ -2,3 +2,3 @@
 line2
-line3
+changed
 line4
";
    assert_eq!(diff, expected);
}

#[test]
fn separated_changes_produce_multiple_hunks() {
    let old = "1\n2\n3\n4\n5\n6\n7\n8\n9\n";
    let new = "1\nTWO\n3\n4\n5\n6\n7\nEIGHT\n9\n";
    let diff = unified_diff("file.txt", old, new, 1).unwrap();
    let expected = "\
--- a/file.txt
+++ b/file.txt
@@ -1,3 +1,3 @@
 1
-2
+TWO
 3
@@ -7,3 +7,3 @@
 7
-8
+EIGHT
 9
";
    assert_eq!(diff, expected);
}

#[test]
fn handles_empty_old_and_empty_new() {
    let created = unified_diff("new.txt", "", "alpha\nbeta\n", 3).unwrap();
    assert_eq!(
        created,
        "--- a/new.txt\n+++ b/new.txt\n@@ -0,0 +1,2 @@\n+alpha\n+beta\n"
    );

    let deleted = unified_diff("old.txt", "alpha\nbeta\n", "", 3).unwrap();
    assert_eq!(
        deleted,
        "--- a/old.txt\n+++ b/old.txt\n@@ -1,2 +0,0 @@\n-alpha\n-beta\n"
    );
}

#[test]
fn normalizes_crlf_line_endings() {
    assert_eq!(unified_diff("win.txt", "a\r\nb\r\n", "a\nb\n", 3), None);

    let diff = unified_diff("win.txt", "a\r\nb\r\n", "a\nc\n", 3).unwrap();
    assert_eq!(
        diff,
        "--- a/win.txt\n+++ b/win.txt\n@@ -1,2 +1,2 @@\n a\n-b\n+c\n"
    );
}
