use clap_complete::Shell;
use modwright::commands::completions::generate_completions;

#[test]
fn generates_completions_for_supported_shells() {
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
        let mut buffer = Vec::new();
        generate_completions(shell, &mut buffer);
        let output = String::from_utf8(buffer).unwrap();
        assert!(!output.is_empty(), "empty completion output for {shell:?}");
        assert!(
            output.contains("modwright"),
            "missing binary name in {shell:?} completions"
        );
    }
}
