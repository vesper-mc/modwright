# Regenerating a ResolutionMod-style Project

This walkthrough creates a universal-kind project equivalent to `ResolutionMod` using `modwright`, then attaches mod-specific dependencies via the user-owned extension point without modifying tool-owned build scripts.

## 1. Scaffold the project

```sh
modwright new "Resolution Mod" \
  --id resolutionmod \
  --group com.resolutionmod \
  --mc 26.3,26.4 \
  --loaders fabric,neoforge,quilt,forge \
  --side client \
  --author nova \
  -y
cd resolutionmod
```

This creates:

- `settings.gradle.kts`, `stonecutter.gradle.kts`, `build.gradle.kts`, `common/build.gradle.kts` (tool-owned)
- `gradle.properties` and `versions/26.3/gradle.properties`, `versions/26.4/gradle.properties`
- `src/main/resources/{fabric.mod.json,quilt.mod.json,META-INF/neoforge.mods.toml,META-INF/mods.toml}`
- `common/src/main/java/com/resolutionmod/ResolutionMod.java`
- `common/src/main/java/com/resolutionmod/mixin/{ResolutionModMixinPlugin,InitMixin}.java`
- `common/src/main/resources/resolutionmod.mixins.json`
- Gradle wrapper files (`gradlew`, `gradlew.bat`, `gradle/wrapper/*`)

No mod-specific dependencies (such as Sodium) leak into the generated template.

## 2. Add a mixin

```sh
modwright mixin add Options --target net.minecraft.client.Options --client
```

## 3. Attach mod-specific dependencies via `common/mod.gradle.kts`

Create `common/mod.gradle.kts` (user-owned, never overwritten by `modwright upgrade`):

```kotlin
val sc = the<dev.kikugie.stonecutter.build.StonecutterBuildExtension>()

repositories {
    maven("https://api.modrinth.com/maven") { name = "Modrinth" }
}

val sodiumVersion = when (sc.current.version) {
    "26.3" -> "mc26.3-0.7.0-fabric"
    "26.4" -> "mc26.4-0.7.0-fabric"
    else -> null
}

if (sodiumVersion != null) {
    dependencies {
        "compileOnly"("maven.modrinth:sodium:$sodiumVersion")
    }
}
```

## 4. Verify and build

```sh
modwright doctor
modwright upgrade --check
modwright build --all --collect
```

Collected jars appear in `dist/` with metadata for Fabric, NeoForge, Quilt, and Forge alongside `resolutionmod.mixins.json`.
