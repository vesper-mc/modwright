use clap::Parser;
use clap_complete::Shell;
use modwright::cli::{Cli, ColorChoice, Command, LONG_VERSION, McCommand, MixinCommand};
use modwright::project::TEMPLATE_SCHEMA_VERSION;

#[test]
fn parses_global_flags_and_subcommands() {
    let cli = Cli::try_parse_from([
        "modwright",
        "--dry-run",
        "-y",
        "--color",
        "never",
        "mc",
        "switch",
        "26.4",
    ])
    .unwrap();
    assert!(cli.dry_run);
    assert!(cli.yes);
    assert_eq!(cli.color, ColorChoice::Never);
    match cli.command {
        Command::Mc(mc) => match mc.command {
            McCommand::Switch(switch) => assert_eq!(switch.version, "26.4"),
            other => panic!("unexpected mc command: {other:?}"),
        },
        other => panic!("unexpected command: {other:?}"),
    }
}

#[test]
fn parses_new_with_csv_flags() {
    let cli = Cli::try_parse_from([
        "modwright",
        "new",
        "My Mod",
        "--mc",
        "26.3,26.4",
        "--loaders",
        "fabric,quilt",
    ])
    .unwrap();
    match cli.command {
        Command::New(args) => {
            assert_eq!(args.name, "My Mod");
            assert_eq!(
                args.mc.as_deref(),
                Some(&["26.3".to_string(), "26.4".to_string()][..])
            );
            assert_eq!(args.loaders.as_ref().map(Vec::len), Some(2));
        }
        other => panic!("unexpected command: {other:?}"),
    }
}

#[test]
fn parses_phase3_commands_and_conflicts() {
    let mixin = Cli::try_parse_from([
        "modwright",
        "mixin",
        "add",
        "GameRenderer",
        "--target",
        "net.minecraft.client.renderer.GameRenderer",
        "--client",
    ])
    .unwrap();
    match mixin.command {
        Command::Mixin(args) => match args.command {
            MixinCommand::Add(add) => {
                assert_eq!(add.name, "GameRenderer");
                assert!(add.client);
                assert!(!add.server);
                assert!(!add.common);
            }
        },
        other => panic!("unexpected command: {other:?}"),
    }

    assert!(
        Cli::try_parse_from([
            "modwright",
            "mixin",
            "add",
            "Foo",
            "--target",
            "a.B",
            "--client",
            "--server",
        ])
        .is_err()
    );

    let build = Cli::try_parse_from(["modwright", "build", "--all", "--collect"]).unwrap();
    match build.command {
        Command::Build(args) => {
            assert!(args.all);
            assert!(args.collect);
        }
        other => panic!("unexpected command: {other:?}"),
    }

    assert!(Cli::try_parse_from(["modwright", "build", "--all", "--version", "26.4"]).is_err());

    let run = Cli::try_parse_from(["modwright", "run", "--version", "26.4"]).unwrap();
    assert!(matches!(run.command, Command::Run(_)));
    let clean = Cli::try_parse_from(["modwright", "clean"]).unwrap();
    assert!(matches!(clean.command, Command::Clean));

    let completions = Cli::try_parse_from(["modwright", "completions", "fish"]).unwrap();
    match completions.command {
        Command::Completions(args) => assert_eq!(args.shell, Shell::Fish),
        other => panic!("unexpected command: {other:?}"),
    }
}

#[test]
fn parses_upgrade_flags() {
    let cli =
        Cli::try_parse_from(["modwright", "upgrade", "--check", "--diff", "--force"]).unwrap();
    match cli.command {
        Command::Upgrade(args) => {
            assert!(args.check);
            assert!(args.diff);
            assert!(args.force);
        }
        other => panic!("unexpected command: {other:?}"),
    }
}

#[test]
fn long_version_includes_template_schema() {
    assert!(LONG_VERSION.contains(&format!("template schema {TEMPLATE_SCHEMA_VERSION}")));
}
