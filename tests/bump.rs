use semver::Version;

use modwright::commands::bump::compute_next_version;

#[test]
fn bumps_patch_minor_major_and_explicit() {
    let version = Version::parse("1.2.3").unwrap();
    assert_eq!(
        compute_next_version(&version, "patch").unwrap().to_string(),
        "1.2.4"
    );
    assert_eq!(
        compute_next_version(&version, "minor").unwrap().to_string(),
        "1.3.0"
    );
    assert_eq!(
        compute_next_version(&version, "major").unwrap().to_string(),
        "2.0.0"
    );
    assert_eq!(
        compute_next_version(&version, "3.0.0-alpha.1")
            .unwrap()
            .to_string(),
        "3.0.0-alpha.1"
    );
    assert!(compute_next_version(&version, "not-a-version").is_err());
}

#[test]
fn prerelease_bump_clears_prerelease_fields() {
    let version = Version::parse("0.1.0-beta.2").unwrap();
    assert_eq!(
        compute_next_version(&version, "patch").unwrap().to_string(),
        "0.1.1"
    );
    assert_eq!(
        compute_next_version(&version, "minor").unwrap().to_string(),
        "0.2.0"
    );
}
