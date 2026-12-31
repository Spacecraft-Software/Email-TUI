//! Picking a theme: the highlighted one is on the screen at once, Enter keeps it in the settings
//! and Esc goes back.

use ratatui::crossterm::event::KeyEvent;

use super::App;
use super::overlay::Overlay;
use crate::cli::ThemeChoice;
use crate::settings::Watch;
use crate::terminal;
use crate::ui::overlay::{Outcome, Picker};
use crate::ui::theme::{self, Theme, theme};

impl App {
    /// Lists the themes, from the one in use.
    pub(super) fn open_themes(&mut self) {
        let current = self.settings.theme_choice();
        let choices = ThemeChoice::all();
        let items = choices.map(|choice| (choice.label(), choice)).collect();
        let picker = Picker::new("Theme", items).starting_at(|choice| *choice == current);
        self.overlay = Some(Overlay::Theme(picker));
    }

    /// A key for the list of themes.
    pub(super) fn on_theme_key(&mut self, mut picker: Picker<ThemeChoice>, key: KeyEvent) {
        match picker.handle(key) {
            Outcome::Open => {
                if let Some(choice) = picker.chosen() {
                    wear(self.settings.palette_of(&choice));
                }
                self.overlay = Some(Overlay::Theme(picker));
            }
            Outcome::Cancelled => wear(self.settings.palette()),
            Outcome::Done(choice) => self.keep_theme(choice),
        }
    }

    /// Goes by `choice` from now on, or only for this run when the settings can't be written.
    fn keep_theme(&mut self, choice: ThemeChoice) {
        match self.settings.keep_theme(choice.clone()) {
            Ok(()) => {
                self.watch = Watch::new(&self.settings.path);
                self.info(format!("Theme: {}", choice.name()));
            }
            Err(error) => {
                self.settings.picked_theme = Some(choice);
                self.error(format!("Only until you quit: {error:#}"));
            }
        }
        wear(self.settings.palette());
    }
}

/// Draws with `new` from the next frame on, and gives the terminal its background.
fn wear(new: Theme) {
    if new.bg != theme().bg {
        terminal::paint(new.bg);
    }
    theme::set(new);
}

#[cfg(test)]
mod tests {
    use std::fs;

    use ratatui::crossterm::event::KeyCode;

    use super::super::tests::{app, press};
    use super::*;
    use crate::ui::theme::named;

    #[test]
    fn a_theme_is_tried_on_and_esc_goes_back() {
        let (dir, mut app) = app();
        app.settings.path = dir.path().join("settings.toml");
        app.settings.theme = Some(ThemeChoice::Named("steelbore".to_owned()));

        press(&mut app, "Phanzo");
        let tried = theme();
        app.on_key(KeyEvent::from(KeyCode::Esc));

        assert_eq!(Some(tried), named("steelbore-hanzosteel"));
        assert_eq!(Some(theme()), named("steelbore"));
        assert!(!app.settings.path.exists(), "nothing written");
    }

    #[test]
    fn enter_keeps_the_theme_over_the_command_lines() {
        let (dir, mut app) = app();
        app.settings.path = dir.path().join("settings.toml");
        fs::write(&app.settings.path, "mouse = \"off\"\n").expect("written");
        app.settings.picked_theme = Some(ThemeChoice::Named("steelbore-dawn".to_owned()));

        press(&mut app, "Ptokyo");
        app.on_key(KeyEvent::from(KeyCode::Enter));

        assert_eq!(Some(theme()), named("tokyonight"));
        let text = fs::read_to_string(&app.settings.path).expect("the settings");
        assert_eq!(text, "theme = \"tokyonight\"\nmouse = \"off\"\n");
    }

    #[test]
    fn a_theme_that_cannot_be_kept_lasts_for_the_run() {
        let (dir, mut app) = app();
        app.settings.path = dir.path().join("settings.toml");
        fs::write(&app.settings.path, "theme = \n").expect("written");

        press(&mut app, "Ptokyo");
        app.on_key(KeyEvent::from(KeyCode::Enter));

        assert_eq!(Some(theme()), named("tokyonight"));
        let text = fs::read_to_string(&app.settings.path).expect("the settings");
        assert_eq!(text, "theme = \n");
    }
}
