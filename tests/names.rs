use modwright::names::{
    derive_author_slug, derive_class_name, derive_mod_id, is_java_keyword, normalize_mixin_name,
    package_to_path, validate_java_fqcn, validate_java_package, validate_mod_id, validate_semver,
};

#[test]
fn derives_mod_id_from_name() {
    assert_eq!(derive_mod_id("Resolution Mod"), "resolutionmod");
    assert_eq!(derive_mod_id("My Cool-Mod!"), "mycoolmod");
    assert_eq!(derive_mod_id("2Cool"), "mod_2cool");
    assert_eq!(derive_mod_id("!!!"), "mymod");
}

#[test]
fn validates_mod_id() {
    assert!(validate_mod_id("resolutionmod").is_ok());
    assert!(validate_mod_id("my_mod_2").is_ok());
    assert!(validate_mod_id("a").is_err());
    assert!(validate_mod_id("MyMod").is_err());
    assert!(validate_mod_id("2mod").is_err());
    assert!(validate_mod_id("my-mod").is_err());
}

#[test]
fn derives_author_slug_and_avoids_keywords() {
    assert_eq!(derive_author_slug("Nova Dev"), "novadev");
    assert_eq!(derive_author_slug("class"), "classdev");
    assert_eq!(derive_author_slug("123"), "author");
    assert_eq!(derive_author_slug(""), "author");
}

#[test]
fn derives_class_name_from_name() {
    assert_eq!(derive_class_name("Resolution Mod"), "ResolutionMod");
    assert_eq!(derive_class_name("my-cool_mod"), "MyCoolMod");
    assert_eq!(derive_class_name("Foo"), "Foo");
    assert_eq!(derive_class_name("2d Renderer"), "Mod2dRenderer");
    assert_eq!(derive_class_name("---"), "MyMod");
}

#[test]
fn recognizes_java_keywords() {
    assert!(is_java_keyword("class"));
    assert!(is_java_keyword("default"));
    assert!(is_java_keyword("_"));
    assert!(!is_java_keyword("modwright"));
}

#[test]
fn validates_java_package() {
    assert!(validate_java_package("com.example.mymod").is_ok());
    assert!(validate_java_package("com.class.mymod").is_err());
    assert!(validate_java_package("com.default.mymod").is_err());
    assert!(validate_java_package("com..mymod").is_err());
    assert!(validate_java_package("com.123.mymod").is_err());
    assert!(validate_java_package("").is_err());
}

#[test]
fn validates_semver_and_converts_package_to_path() {
    assert!(validate_semver("0.1.0").is_ok());
    assert!(validate_semver("1.2.3-beta.1").is_ok());
    assert!(validate_semver("1.0").is_err());
    assert_eq!(package_to_path("com.example.mymod"), "com/example/mymod");
}

#[test]
fn normalizes_mixin_name() {
    assert_eq!(
        normalize_mixin_name("GameRenderer").unwrap(),
        "GameRendererMixin"
    );
    assert_eq!(
        normalize_mixin_name("GameRendererMixin").unwrap(),
        "GameRendererMixin"
    );
    assert_eq!(normalize_mixin_name("  Options  ").unwrap(), "OptionsMixin");
    assert!(normalize_mixin_name("").is_err());
    assert!(normalize_mixin_name("2Renderer").is_err());
    assert!(normalize_mixin_name("class").is_err());
    assert!(normalize_mixin_name("Bad-Name").is_err());
}

#[test]
fn validates_java_fqcn() {
    assert_eq!(
        validate_java_fqcn("net.minecraft.client.renderer.GameRenderer").unwrap(),
        "GameRenderer"
    );
    assert_eq!(validate_java_fqcn("  foo.Bar_2  ").unwrap(), "Bar_2");
    assert!(validate_java_fqcn("GameRenderer").is_err());
    assert!(validate_java_fqcn("net..GameRenderer").is_err());
    assert!(validate_java_fqcn("net.class.GameRenderer").is_err());
    assert!(validate_java_fqcn("net.minecraft.2Bad").is_err());
    assert!(validate_java_fqcn("net.minecraft.Bad-Name").is_err());
}
