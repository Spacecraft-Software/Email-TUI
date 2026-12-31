//! The command line: which account to open, the theme, and the demo.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use serde::Deserialize;

use crate::ui::theme;

/// The theme setting that leaves the choice to the declarations.
const AUTO: &str = "auto";

/// A terminal mail client on top of Himalaya.
#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    /// A Himalaya configuration file (repeatable), read instead of the accounts in nitidus's
    /// settings.
    #[arg(short, long = "config", value_name = "FILE")]
    pub config: Vec<PathBuf>,

    /// The account to open, the default one otherwise.
    #[arg(short, long)]
    pub account: Option<String>,

    /// The mailbox to open first.
    #[arg(short, long)]
    pub mailbox: Option<String>,

    /// The Steelbore color theme, such as `steelbore-dawn`; `auto`, the default, follows the one
    /// declared for the user or the system.
    #[arg(long, value_name = "NAME")]
    pub theme: Option<ThemeChoice>,

    /// Say on stderr which theme is used and what decided it.
    #[arg(short, long)]
    pub verbose: bool,

    /// nitidus's own settings; ~/.config/nitidus/config.toml otherwise.
    #[arg(long, value_name = "FILE")]
    pub settings: Option<PathBuf>,

    /// What to run instead of the configured account.
    #[command(subcommand)]
    pub command: Option<CliCommand>,
}

/// The subcommands.
#[derive(Debug, Subcommand)]
pub enum CliCommand {
    /// Open fake accounts, no login needed.
    Demo(DemoArgs),

    /// Send what is due from every account and exit, for a scheduler to run while nitidus is
    /// closed.
    Send,
}

/// How the demo runs.
#[derive(Debug, Args)]
pub struct DemoArgs {
    /// Where to write the fake accounts; a temporary directory otherwise.
    #[arg(long)]
    pub dir: Option<PathBuf>,

    /// Seed a pimdir store instead of Maildir (writes stay queued: no sync engine runs).
    #[arg(long)]
    pub pimdir: bool,

    /// Write the accounts and print the config path without starting the UI, to point another
    /// client at the same mail.
    #[arg(long, requires = "dir")]
    pub setup_only: bool,
}

/// The theme the user asked for.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(from = "ThemeSetting")]
pub enum ThemeChoice {
    /// The one declared for the user or the system, else the default.
    #[default]
    Auto,

    /// The one called this.
    Named(String),
}

/// How the settings may write a theme.
#[derive(Deserialize)]
#[serde(untagged)]
enum ThemeSetting {
    /// `theme = "steelbore"`.
    Name(String),

    /// `name = "steelbore"` under `[theme]`.
    Table {
        /// The theme's name.
        name: String,
    },
}

impl From<ThemeSetting> for ThemeChoice {
    fn from(setting: ThemeSetting) -> Self {
        match setting {
            ThemeSetting::Name(name) | ThemeSetting::Table { name } => Self::from(name),
        }
    }
}

impl From<String> for ThemeChoice {
    fn from(name: String) -> Self {
        if name == AUTO {
            Self::Auto
        } else {
            Self::Named(name)
        }
    }
}

impl ThemeChoice {
    /// Every choice there is.
    pub fn all() -> impl Iterator<Item = Self> {
        let named = theme::slugs().map(|slug| Self::Named(slug.to_owned()));
        std::iter::once(Self::Auto).chain(named)
    }

    /// The theme picked, unless that is left to the declarations.
    pub fn slug(&self) -> Option<&str> {
        match self {
            Self::Auto => None,
            Self::Named(name) => Some(name),
        }
    }

    /// The name the command line and the settings know it by.
    pub fn name(&self) -> &str {
        self.slug().unwrap_or(AUTO)
    }

    /// Its name, to pick it by.
    pub fn label(&self) -> String {
        match self {
            Self::Auto => format!("{AUTO}   follows the system"),
            Self::Named(name) => name.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demo_takes_its_own_flags() {
        let cli = Cli::try_parse_from(["nitidus", "--theme", "tokyonight", "demo", "--pimdir"])
            .expect("valid arguments");

        assert!(matches!(
            cli.command,
            Some(CliCommand::Demo(DemoArgs {
                pimdir: true,
                setup_only: false,
                ..
            }))
        ));
        assert_eq!(cli.theme, Some(ThemeChoice::Named("tokyonight".to_owned())));
    }

    #[test]
    fn a_theme_is_set_by_name_or_in_a_table() {
        /// Settings with only a theme.
        #[derive(Deserialize)]
        struct Themed {
            /// The theme.
            theme: ThemeChoice,
        }
        let read = |text: &str| toml::from_str::<Themed>(text).expect("a theme").theme;

        let dawn = ThemeChoice::Named("steelbore-dawn".to_owned());
        assert_eq!(read("theme = \"steelbore-dawn\""), dawn);
        assert_eq!(read("[theme]\nname = \"steelbore-dawn\""), dawn);
        assert_eq!(read("theme = \"auto\""), ThemeChoice::Auto);
    }

    #[test]
    fn setup_only_needs_a_directory_to_leave_the_accounts_in() {
        let error =
            Cli::try_parse_from(["nitidus", "demo", "--setup-only"]).expect_err("a refusal");

        assert_eq!(
            error.kind(),
            clap::error::ErrorKind::MissingRequiredArgument
        );
    }
}
