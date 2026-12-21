use modwright::mixins_json::{MixinSide, add_mixin};
use modwright::project::ModSide;

const BASE_CLIENT_JSON: &str = r#"{
  "required": true,
  "minVersion": "0.8",
  "package": "${mod_package}.mixin",
  "plugin": "${mod_package}.mixin.SampleModMixinPlugin",
  "compatibilityLevel": "${mixin_compat}",
  "client": [
    "InitMixin"
  ],
  "injectors": {
    "defaultRequire": 1
  }
}
"#;

#[test]
fn appends_to_existing_side_array_preserving_order() {
    let updated = add_mixin(BASE_CLIENT_JSON, "GameRendererMixin", MixinSide::Client).unwrap();
    let expected = r#"{
  "required": true,
  "minVersion": "0.8",
  "package": "${mod_package}.mixin",
  "plugin": "${mod_package}.mixin.SampleModMixinPlugin",
  "compatibilityLevel": "${mixin_compat}",
  "client": [
    "InitMixin",
    "GameRendererMixin"
  ],
  "injectors": {
    "defaultRequire": 1
  }
}
"#;
    assert_eq!(updated, expected);
}

#[test]
fn inserts_missing_side_array_before_injectors() {
    let updated = add_mixin(BASE_CLIENT_JSON, "LevelMixin", MixinSide::Common).unwrap();
    let expected = r#"{
  "required": true,
  "minVersion": "0.8",
  "package": "${mod_package}.mixin",
  "plugin": "${mod_package}.mixin.SampleModMixinPlugin",
  "compatibilityLevel": "${mixin_compat}",
  "client": [
    "InitMixin"
  ],
  "mixins": [
    "LevelMixin"
  ],
  "injectors": {
    "defaultRequire": 1
  }
}
"#;
    assert_eq!(updated, expected);
}

#[test]
fn appends_to_end_when_injectors_missing() {
    let raw = r#"{"required": true}"#;
    let updated = add_mixin(raw, "ServerMixin", MixinSide::Server).unwrap();
    assert_eq!(
        updated,
        "{\n  \"required\": true,\n  \"server\": [\n    \"ServerMixin\"\n  ]\n}\n"
    );
}

#[test]
fn rejects_duplicates_invalid_json_and_non_array_sides() {
    assert!(add_mixin(BASE_CLIENT_JSON, "InitMixin", MixinSide::Client).is_err());
    assert!(add_mixin(BASE_CLIENT_JSON, "InitMixin", MixinSide::Common).is_err());
    assert!(add_mixin("{not json", "FooMixin", MixinSide::Client).is_err());
    assert!(add_mixin("[]", "FooMixin", MixinSide::Client).is_err());
    assert!(add_mixin(r#"{"client": "InitMixin"}"#, "FooMixin", MixinSide::Client).is_err());
}

#[test]
fn maps_mod_side_to_mixin_side() {
    assert_eq!(MixinSide::from_mod_side(ModSide::Client), MixinSide::Client);
    assert_eq!(MixinSide::from_mod_side(ModSide::Server), MixinSide::Server);
    assert_eq!(MixinSide::from_mod_side(ModSide::Both), MixinSide::Common);
}
