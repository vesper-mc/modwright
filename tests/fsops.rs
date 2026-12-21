use std::fs;

use modwright::fsops::FsPlan;

#[test]
fn add_text_normalizes_line_endings_and_binary_is_preserved() {
    let mut plan = FsPlan::new();
    plan.add_text("script.sh", "a\r\nb\n", true);
    plan.add_text("script.bat", "a\nb\r\n", false);
    plan.add_binary("bin/data.bin", vec![1u8, 2, 3], false);

    assert_eq!(plan.text_content("script.sh"), Some("a\nb\n"));
    assert_eq!(plan.text_content("script.bat"), Some("a\r\nb\r\n"));
    assert_eq!(plan.text_content("bin/data.bin"), None);
    assert_eq!(
        plan.paths(),
        vec!["bin/data.bin", "script.bat", "script.sh"]
    );
    assert_eq!(
        plan.describe(),
        vec![
            "create bin/data.bin (3 bytes)",
            "create script.bat",
            "create script.sh (executable)",
        ]
    );
}

#[test]
fn update_text_preserves_crlf_and_deletes_work() {
    let dir = assert_fs::TempDir::new().unwrap();
    let file = dir.path().join("gradle.properties");
    fs::write(&file, "a=1\r\nb=2\r\n").unwrap();
    let victim_file = dir.path().join("old.txt");
    fs::write(&victim_file, "bye").unwrap();
    let victim_dir = dir.path().join("versions/26.3");
    fs::create_dir_all(&victim_dir).unwrap();
    fs::write(victim_dir.join("gradle.properties"), "mc.next=26.4\n").unwrap();

    let mut plan = FsPlan::new();
    plan.update_text("gradle.properties", "a=1\r\nb=3\r\n");
    plan.delete_file("old.txt");
    plan.delete_dir("versions/26.3");

    let description = plan.describe();
    assert!(description.contains(&"update gradle.properties".to_string()));
    assert!(description.contains(&"delete old.txt".to_string()));
    assert!(description.contains(&"delete versions/26.3/".to_string()));

    plan.apply(dir.path()).unwrap();

    assert_eq!(fs::read_to_string(&file).unwrap(), "a=1\r\nb=3\r\n");
    assert!(!victim_file.exists());
    assert!(!victim_dir.exists());
}
