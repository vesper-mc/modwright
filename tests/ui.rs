use modwright::cli::ColorChoice;
use modwright::project::ModSide;
use modwright::ui::Ui;

#[test]
fn new_tracks_verbose_and_color_choices() {
    let auto_ui = Ui::new(false, ColorChoice::Auto, false);
    assert!(!auto_ui.is_verbose());

    let verbose_ui = Ui::new(true, ColorChoice::Always, true);
    assert!(verbose_ui.is_verbose());

    let plain_ui = Ui::new(true, ColorChoice::Never, true);
    assert!(plain_ui.is_verbose());
}

#[test]
fn yes_mode_disables_interactivity_and_returns_defaults() {
    let ui = Ui::new(true, ColorChoice::Never, false);
    assert!(!ui.is_interactive());
    assert_eq!(ui.prompt_text("Name", "default").unwrap(), "default");
    assert_eq!(ui.prompt_side(ModSide::Server).unwrap(), ModSide::Server);
    assert!(ui.confirm("Continue?", false).unwrap());
}

#[test]
fn confirm_errors_when_non_interactive_without_yes() {
    let ui = Ui::new(false, ColorChoice::Never, false);
    if !ui.is_interactive() {
        let err = ui.confirm("Continue?", false).unwrap_err();
        assert_eq!(err.exit_code(), 1);
    }
}
