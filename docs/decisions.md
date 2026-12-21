# Design Decisions

Recorded architectural and design choices for `modwright`.

## 1. Template engine delimiters

**Decision:** Use minijinja's default delimiters (`{{ }}` and `{% %}`).

Gradle and Kotlin DSL scripts use `${...}` and `$identifier` for string interpolation and resource expansion. Those do not collide with `{{ }}` / `{% %}`, so Kotlin templates remain readable and Gradle placeholders pass through untouched. Verified in `tests/template.rs` (`gradle_placeholders_survive_minijinja_rendering`).

## 2. Active version switching

**Decision:** Perform a targeted, line-preserving replacement of `stonecutter active "<ver>"` in `stonecutter.gradle.kts` and update `mc.active` in `gradle.properties`.

This is instant, offline, compatible with `--dry-run`, and fails loudly if the directive is missing or duplicated. Invoking Gradle (`Set active project to <ver>`) would require a JVM startup and break offline/dry-run behavior. Verified in `tests/project.rs`.

## 3. Gradle convention plugin vs `modwright upgrade`

**Decision:** Defer a convention plugin; use `modwright upgrade` for v1.

Tool-owned files are listed explicitly per template schema version in `src/template/owned.rs`. `modwright upgrade` compares the project's `modwright.template` version, computes unified diffs, detects local modifications against the previous schema's render, and prompts or requires `--force` before overwriting. Custom build logic belongs in the user-owned `common/mod.gradle.kts` extension point.

## 4. Shared config helper in `common/`

**Decision:** Do not generate a config helper in v1.

Generated projects stay minimal and dependency-free: `common/` contains only `<ModClass>.java`, `<ModClass>MixinPlugin.java`, and (for `universal`) `InitMixin.java`. Users can add their own config utilities or dependencies via `common/mod.gradle.kts`.

## 5. Unknown and new Minecraft versions

**Decision:** Gate unknown versions behind `--allow-unknown-mc`, falling back to defaults from `data/minecraft.toml` and writing `versions/<mc>/gradle.properties`.

Because build scripts read `mc.java`, `mc.next`, `mc.mixin_compat`, and loader minimums from `versions/<mc>/gradle.properties`, users can immediately override per-version values by hand without waiting for a CLI release. An external user override file (`~/.config/modwright/minecraft.toml`) and `modwright mc update-table` remain post-v1 work.
