// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which theme to draw with (Steelbore Standard, section 11.6.3).
//!
//! First a palette: the one picked in nitidus, else the user's declaration, `$SPACECRAFT_THEME`,
//! the system's declaration, or the default. Then a variant of it, for `$NO_COLOR`,
//! color-vision deficiency or high contrast. A name no theme has is passed over with a warning.

use std::fmt::{self, Display, Formatter};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{env, fs};

use anyhow::{Context as _, Result};
use serde::Deserialize;

use super::{DEFAULT, MONO, SIBLINGS, Theme, named, slugs};

/// The system's declaration.
const SYSTEM_FILE: &str = "/etc/steelbore/theme.toml";

/// The user's declaration, in the configuration directory.
const USER_FILE: &str = "steelbore/theme.toml";

/// What a high-contrast variant's name ends in.
const HIGH_CONTRAST: &str = "-high-contrast";

/// What the machine and the user say about themes outside nitidus. Nothing by default.
#[derive(Clone, Debug, Default)]
pub struct Declared {
    /// The user's declaration.
    user: Declaration,

    /// `$SPACECRAFT_THEME`.
    environment: Option<String>,

    /// The system's declaration.
    system: Declaration,

    /// Whether `$NO_COLOR` asks for the terminal's own colors.
    colors: Colors,

    /// Whether `$SPACECRAFT_A11Y` asks for the accessible mode.
    access: Access,

    /// The declarations that couldn't be read, and why.
    unread: Vec<String>,
}

/// Whether to use colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Colors {
    /// The theme's.
    #[default]
    Theme,

    /// The terminal's own.
    Terminal,
}

/// Whether the accessible mode is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Access {
    /// It isn't.
    #[default]
    Standard,

    /// It is.
    Accessible,
}

/// A declaration file.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct DeclarationFile {
    /// What it declares.
    theme: Declaration,

    /// What it says about itself.
    #[serde(rename = "meta")]
    _meta: Meta,
}

/// What a declaration file can say about the theme.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
struct Declaration {
    /// The theme to use.
    active: Option<String>,

    /// Whether to use the high-contrast variant.
    high_contrast: Option<bool>,

    /// Whether to use the variant for color-vision deficiency.
    cvd: Option<bool>,

    /// For graphical programs: the theme when the desktop is dark.
    #[serde(rename = "dark")]
    _dark: Option<String>,

    /// For graphical programs: the theme when the desktop is light.
    #[serde(rename = "light")]
    _light: Option<String>,

    /// For graphical programs: whether to follow the desktop.
    #[serde(rename = "follow-color-scheme")]
    _follow_color_scheme: Option<bool>,
}

/// What a declaration file can say about itself.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Meta {
    /// The section of the Standard it is written for.
    #[serde(rename = "standard")]
    _standard: Option<String>,

    /// What wrote it.
    #[serde(rename = "source")]
    _source: Option<String>,
}

/// The theme to draw with, and why it is that one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// The theme's name.
    pub slug: &'static str,

    /// What decided the palette.
    source: Source,

    /// What decided the variant.
    overlay: Overlay,

    /// What was passed over or couldn't be read.
    pub warnings: Vec<String>,
}

/// What can name a palette, the strongest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// The command line, nitidus's settings or its list of themes.
    Picked,

    /// The user's declaration.
    User,

    /// `$SPACECRAFT_THEME`.
    Environment,

    /// The system's declaration.
    System,

    /// Nothing else.
    Default,
}

/// What can ask for a variant of a palette, the strongest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Overlay {
    /// The palette was named as that variant.
    Pinned,

    /// `$NO_COLOR`.
    NoColor,

    /// A declared color-vision deficiency.
    ColorVision,

    /// The same, with high contrast.
    ColorVisionHighContrast,

    /// The accessible mode, or declared high contrast.
    HighContrast,

    /// Nothing: the palette as it is.
    None,
}

impl Declared {
    /// Reads the declarations and the environment. One that can't be read is left out, with a
    /// warning.
    pub fn here() -> Self {
        let mut unread = Vec::new();
        let mut declaration = |path: Option<PathBuf>| {
            let found = path.map_or_else(|| Ok(Declaration::default()), |path| read(&path));
            found.unwrap_or_else(|error| {
                unread.push(format!("{error:#}"));
                Declaration::default()
            })
        };
        let user = declaration(user_file());
        let system = declaration(Some(SYSTEM_FILE.into()));
        Self {
            user,
            environment: set("SPACECRAFT_THEME"),
            system,
            colors: set("NO_COLOR").map_or(Colors::Theme, |_| Colors::Terminal),
            access: Access::of(set("SPACECRAFT_A11Y").as_deref()),
            unread,
        }
    }

    /// The theme to draw with when `picked` is the one asked for in nitidus.
    pub fn resolve(&self, picked: Option<&str>) -> Resolved {
        let mut warnings = self.unread.clone();
        let (slug, source) = self.palette(picked, &mut warnings);
        let (slug, overlay) = self.variant(slug, source);
        Resolved {
            slug,
            source,
            overlay,
            warnings,
        }
    }

    /// The strongest source that names a theme there is, and that theme.
    fn palette(&self, picked: Option<&str>, warnings: &mut Vec<String>) -> (&'static str, Source) {
        let sources = [
            (Source::Picked, picked),
            (Source::User, self.user.active.as_deref()),
            (Source::Environment, self.environment.as_deref()),
            (Source::System, self.system.active.as_deref()),
        ];
        for (source, slug) in sources {
            let Some(slug) = slug else { continue };
            if let Some(found) = registered(slug) {
                return (found, source);
            }
            warnings.push(format!("no theme is called {slug:?}, named by {source}"));
        }
        (DEFAULT, Source::Default)
    }

    /// The variant of the palette `slug` to draw with.
    fn variant(&self, slug: &'static str, source: Source) -> (&'static str, Overlay) {
        let base = base_of(slug);
        // The system declares a palette for everyone; only the user pins a variant.
        if base != Some(slug) && source != Source::System {
            return (slug, Overlay::Pinned);
        }
        let base = base.unwrap_or(DEFAULT);
        let overlay = self.overlay();
        let sibling = sibling_of(base);
        let wanted = match overlay {
            Overlay::NoColor => MONO.to_owned(),
            Overlay::ColorVision => sibling.to_owned(),
            Overlay::ColorVisionHighContrast => format!("{sibling}{HIGH_CONTRAST}"),
            Overlay::HighContrast => format!("{base}{HIGH_CONTRAST}"),
            Overlay::Pinned | Overlay::None => base.to_owned(),
        };
        registered(&wanted).map_or((base, Overlay::None), |found| (found, overlay))
    }

    /// The strongest reason there is for a variant.
    fn overlay(&self) -> Overlay {
        let either = |user: Option<bool>, system: Option<bool>| user.or(system) == Some(true);
        let color_vision = either(self.user.cvd, self.system.cvd);
        let declared = either(self.user.high_contrast, self.system.high_contrast);
        let contrast = declared || self.access == Access::Accessible;
        match (self.colors, color_vision, contrast) {
            (Colors::Terminal, _, _) => Overlay::NoColor,
            (Colors::Theme, true, true) => Overlay::ColorVisionHighContrast,
            (Colors::Theme, true, false) => Overlay::ColorVision,
            (Colors::Theme, false, true) => Overlay::HighContrast,
            (Colors::Theme, false, false) => Overlay::None,
        }
    }
}

impl Access {
    /// What `$SPACECRAFT_A11Y` asks for.
    fn of(value: Option<&str>) -> Self {
        match value {
            None | Some("0" | "false") => Self::Standard,
            Some(_) => Self::Accessible,
        }
    }
}

impl Resolved {
    /// Its colors.
    pub fn theme(&self) -> Theme {
        named(self.slug).unwrap_or(super::TERMINAL)
    }
}

impl Display for Resolved {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "theme {}, from {}", self.slug, self.source)?;
        let why = match self.overlay {
            Overlay::Pinned => "named as that variant",
            Overlay::NoColor => "without color for NO_COLOR",
            Overlay::ColorVision => "for color-vision deficiency",
            Overlay::ColorVisionHighContrast => "for color-vision deficiency and high contrast",
            Overlay::HighContrast => "for high contrast",
            Overlay::None => return Ok(()),
        };
        write!(f, ", {why}")
    }
}

impl Display for Source {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Picked => "nitidus's own settings",
            Self::User => "the user's steelbore/theme.toml",
            Self::Environment => "SPACECRAFT_THEME",
            Self::System => SYSTEM_FILE,
            Self::Default => "the default",
        })
    }
}

/// The theme called `slug`, by its lasting name.
fn registered(slug: &str) -> Option<&'static str> {
    slugs().find(|&known| known == slug)
}

/// The palette `slug` is, or is a variant of; none for the terminal's own colors.
fn base_of(slug: &str) -> Option<&'static str> {
    let plain = slug.strip_suffix(HIGH_CONTRAST).unwrap_or(slug);
    let found = SIBLINGS
        .iter()
        .find(|&&(base, sibling)| base == plain || sibling == plain);
    found.map(|&(base, _)| base)
}

/// The variant of the palette `base` for color-vision deficiency.
fn sibling_of(base: &'static str) -> &'static str {
    let found = SIBLINGS.iter().find(|&&(known, _)| known == base);
    found.map_or(base, |&(_, sibling)| sibling)
}

/// The variable `name`, unless it is empty.
fn set(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

/// Where the user's declaration would be.
fn user_file() -> Option<PathBuf> {
    let configured = set("XDG_CONFIG_HOME").map(PathBuf::from);
    let directory = configured
        .filter(|path| path.is_absolute())
        .or_else(|| Some(env::home_dir()?.join(".config")))?;
    Some(directory.join(USER_FILE))
}

/// The declaration at `path`, an empty one when there is no such file.
fn read(path: &Path) -> Result<Declaration> {
    let text = match fs::read_to_string(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Declaration::default()),
        read => read.with_context(|| format!("read {}", path.display()))?,
    };
    let file: DeclarationFile =
        toml::from_str(&text).with_context(|| format!("understand {}", path.display()))?;
    Ok(file.theme)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    /// A declaration of `active`.
    fn active(slug: &str) -> Declaration {
        Declaration {
            active: Some(slug.to_owned()),
            ..Declaration::default()
        }
    }

    /// Three different palettes from the three places outside nitidus.
    fn declared() -> Declared {
        Declared {
            user: active("tokyonight"),
            environment: Some("steelbore-blue".to_owned()),
            system: active("steelbore-green"),
            ..Declared::default()
        }
    }

    #[test]
    fn each_source_gives_way_to_the_one_before_it() {
        let mut declared = declared();
        let mut found = vec![declared.resolve(Some("steelbore-dawn")).slug];
        found.push(declared.resolve(None).slug);
        declared.user = Declaration::default();
        found.push(declared.resolve(None).slug);
        declared.environment = None;
        found.push(declared.resolve(None).slug);
        declared.system = Declaration::default();
        found.push(declared.resolve(None).slug);

        assert_eq!(
            found,
            [
                "steelbore-dawn",
                "tokyonight",
                "steelbore-blue",
                "steelbore-green",
                "steelbore",
            ]
        );
    }

    #[test]
    fn a_name_no_theme_has_is_passed_over_with_a_warning() {
        let resolved = declared().resolve(Some("gruvbox"));

        assert_eq!(resolved.slug, "tokyonight");
        assert_eq!(
            resolved.warnings,
            ["no theme is called \"gruvbox\", named by nitidus's own settings"]
        );
    }

    #[rstest]
    #[case::contrast(Some(true), None, Access::Standard, "tokyonight-high-contrast")]
    #[case::accessible(None, None, Access::Accessible, "tokyonight-high-contrast")]
    #[case::color_vision(None, Some(true), Access::Standard, "tokyonight-cvd")]
    #[case::both(
        Some(true),
        Some(true),
        Access::Standard,
        "tokyonight-cvd-high-contrast"
    )]
    #[case::neither(Some(false), Some(false), Access::Standard, "tokyonight")]
    fn a_signal_picks_a_variant_of_the_same_palette(
        #[case] high_contrast: Option<bool>,
        #[case] cvd: Option<bool>,
        #[case] access: Access,
        #[case] expected: &str,
    ) {
        let declared = Declared {
            user: active("tokyonight"),
            system: Declaration {
                high_contrast,
                cvd,
                ..active("steelbore")
            },
            access,
            ..Declared::default()
        };

        assert_eq!(declared.resolve(None).slug, expected);
    }

    #[test]
    fn no_color_outranks_the_other_signals_but_not_a_variant_named_outright() {
        let declared = Declared {
            system: Declaration {
                cvd: Some(true),
                ..Declaration::default()
            },
            colors: Colors::Terminal,
            ..Declared::default()
        };

        assert_eq!(declared.resolve(Some("steelbore-blue")).slug, MONO);
        assert_eq!(
            declared.resolve(Some("steelbore-blue-cvd")).slug,
            "steelbore-blue-cvd"
        );
    }

    #[test]
    fn a_palette_made_for_color_vision_deficiency_is_its_own_variant() {
        let declared = Declared {
            user: Declaration {
                cvd: Some(true),
                ..active("steelbore-umbra-cvd")
            },
            ..Declared::default()
        };

        assert_eq!(declared.resolve(None).slug, "steelbore-umbra-cvd");
    }

    #[test]
    fn the_report_says_what_decided() {
        let declared = Declared {
            environment: Some("steelbore-hanzosteel".to_owned()),
            access: Access::Accessible,
            ..Declared::default()
        };

        assert_eq!(
            declared.resolve(None).to_string(),
            "theme steelbore-hanzosteel-high-contrast, from SPACECRAFT_THEME, for high contrast"
        );
    }

    #[test]
    fn a_declaration_is_read_as_the_system_writes_it() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("theme.toml");
        let text = "[theme]\nactive = \"tokyonight\"\ndark = \"tokyonight\"\nlight = \"none\"\n\
                    follow-color-scheme = true\nhigh-contrast = true\n\
                    [meta]\nstandard = \"11.6\"\nsource = \"bravais\"\n";
        fs::write(&path, text).expect("written");

        let declaration = read(&path).expect("a declaration");

        assert_eq!(declaration.active.as_deref(), Some("tokyonight"));
        assert_eq!(declaration.high_contrast, Some(true));
    }

    #[test]
    fn a_missing_declaration_declares_nothing_and_a_mistaken_one_is_an_error() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("theme.toml");

        assert!(read(&path).expect("nothing").active.is_none());
        fs::write(&path, "[theme]\nactiv = \"tokyonight\"\n").expect("written");
        assert!(read(&path).is_err());
    }
}
