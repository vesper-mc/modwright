# modwright

Make a Minecraft mod without first spending an evening setting up the project.

## Why does this exist?

Way too much time goes into setting up a project, even for the simplest mod. It gets worse if you want it to be multiplatform and multiversional: Gradle, Stonecutter, loader metadata for every platform, mixin configs, per-version properties, and so on.

`modwright` is the fix. It shrinks that 30 minutes of setup into 1. One command gives you a repo that builds, and you get to write the actual mod.

Supported Minecraft versions: 26.x+.

## Install

With Rust installed:

```sh
cargo install modwright
```

Or from a checkout of this repo:

```sh
cargo install --path .
```

Either way you get two commands: `modwright` and the shorter alias `mw`.

Prebuilt binaries for Linux, macOS and Windows are set up through cargo-dist on the GitHub Releases page, if you'd rather not have Rust around.

You'll still need a JDK to build the mod itself. Not to generate it, just to build it. `modwright doctor` will tell you if something's missing.

## Use it

Make a mod:

```sh
modwright new "My Cool Mod" --mc 26.3,26.4 --loaders fabric,neoforge
cd mycoolmod
```

Leave out the flags and it'll just ask you questions instead.

Build it:

```sh
modwright build --all --collect
```

Run it:

```sh
modwright run
```

That's the whole loop. A few other things you'll probably want later:

```sh
modwright doctor                  # is my setup okay?
modwright mc add 26.4.1           # support another Minecraft version
modwright loader add quilt        # support another loader
modwright mixin add GameRenderer --target net.minecraft.client.renderer.GameRenderer
modwright bump minor --tag        # bump the version and git tag it
modwright upgrade --diff          # see what a newer modwright would change
```

Run `modwright --help` for everything else. Add `--dry-run` to anything if you want to see what it would do first.

## Good to know

- **No lock-in.** The generated project builds with plain `./gradlew`. Delete modwright tomorrow and nothing breaks.
- **Two project kinds.** The default (`universal`) is one jar that works on every loader you picked. If you need separate jars per loader, use `--kind multiloader`.
- **`gradle.properties` is the source of truth** for the mod's name, id, versions and loaders. `modwright` edits it in place without reformatting your stuff.
- **Your own build logic** goes in `common/mod.gradle.kts`, which modwright never touches. Upgrades only rewrite the files it owns, and they show you a diff first if you've edited any of them.
- **Shell completions:** `modwright completions bash` (or zsh, fish, powershell, elvish).

## License

MIT. Do whatever, make cool mods.
