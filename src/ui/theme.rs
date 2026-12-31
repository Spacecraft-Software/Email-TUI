//! Colors, by role. Every one comes from a Steelbore palette (Steelbore Standard, section 11).
//!
//! A palette has three backgrounds, too close to each other to tell panes apart, so panes and
//! panels have drawn edges. Its text colors aren't all readable as text: `Tokens::theme` measures
//! them, and the tests below check every theme against WCAG 2.2.

mod contrast;
pub mod resolution;
mod steelbore;

use std::cell::Cell;

use ratatui::style::{Color, Modifier, Style};

use self::contrast::{TEXT, ratio};
use self::steelbore::{SIBLINGS, THEMES};

/// The palette nitidus is designed with, and falls back to.
pub const DEFAULT: &str = "steelbore";

/// The theme that leaves colors to the terminal.
pub const MONO: &str = "steelbore-mono";

/// A palette as the Standard names its colors.
#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    /// What the palette is called in settings and declarations.
    slug: &'static str,

    /// The canvas under everything.
    background: Color,

    /// The fill further from the canvas; never a text color.
    surface: Color,

    /// The fill closer to the canvas; never a text color.
    surface_alt: Color,

    /// Body text.
    foreground: Color,

    /// The brand's accent, too weak for text in a few palettes.
    accent: Color,

    /// Links, labels and structure.
    structure: Color,

    /// Success.
    success: Color,

    /// Errors.
    error: Color,

    /// Warnings.
    warning: Color,

    /// What has the keys.
    focus: Color,

    /// Drawn edges.
    border: Color,
}

impl Tokens {
    /// The palette `slug`, its colors as `0xRRGGBB` in the order of the fields.
    const fn new(slug: &'static str, colors: [u32; 11]) -> Self {
        Self {
            slug,
            background: Color::from_u32(colors[0]),
            surface: Color::from_u32(colors[1]),
            surface_alt: Color::from_u32(colors[2]),
            foreground: Color::from_u32(colors[3]),
            accent: Color::from_u32(colors[4]),
            structure: Color::from_u32(colors[5]),
            success: Color::from_u32(colors[6]),
            error: Color::from_u32(colors[7]),
            warning: Color::from_u32(colors[8]),
            focus: Color::from_u32(colors[9]),
            border: Color::from_u32(colors[10]),
        }
    }

    /// The palette by nitidus's roles.
    fn theme(&self) -> Theme {
        let accent = self.accent_text();
        Theme {
            bg: self.background,
            sidebar: self.background,
            reader: self.background,
            header: self.surface_alt,
            bar: self.surface_alt,
            selected: self.surface,
            selected_dim: self.surface_alt,
            picked: Modifier::empty(),
            fg: self.foreground,
            dim: self.foreground,
            faint: self.text(self.structure, &[self.background, self.surface_alt]),
            accent,
            mark: self.accent,
            focus: self.focus,
            border: self.border,
            unread: accent,
            flagged: self.warning,
            error: self.error,
            ok: self.success,
            chip: self.surface,
            band: self.surface_alt,
            backdrop: self.background,
        }
    }

    /// The accent where it is readable as text on every fill, else the body text's color.
    fn accent_text(&self) -> Color {
        let fills = [self.background, self.surface_alt, self.surface];
        self.text(self.accent, &fills)
    }

    /// `color` where it is readable as text on all of `fills`, else the body text's.
    fn text(&self, color: Color, fills: &[Color]) -> Color {
        let readable = |&fill: &Color| ratio(color, fill).is_some_and(|found| found >= TEXT);
        if fills.iter().all(readable) {
            color
        } else {
            self.foreground
        }
    }
}

/// A palette, named by role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// The list and main background.
    pub bg: Color,

    /// The sidebar's background.
    pub sidebar: Color,

    /// The reader's background.
    pub reader: Color,

    /// Header cards and floating panels.
    pub header: Color,

    /// The title and status bars.
    pub bar: Color,

    /// The focused selection.
    pub selected: Color,

    /// A selection without focus, and marked rows.
    pub selected_dim: Color,

    /// What else sets off the focused selection, where there is no fill to do it.
    pub picked: Modifier,

    /// Body text.
    pub fg: Color,

    /// Secondary text: read senders and subjects, field values.
    pub dim: Color,

    /// Labels, read dates and signatures; never on a selected row or a chip.
    pub faint: Color,

    /// Links, titles and other text that stands out.
    pub accent: Color,

    /// Glyphs that stand out; too weak for text in some palettes.
    pub mark: Color,

    /// The edge of what has the keys.
    pub focus: Color,

    /// The edges of panes and panels, and of a selection without focus.
    pub border: Color,

    /// Unread counts and dates.
    pub unread: Color,

    /// The flag star.
    pub flagged: Color,

    /// Errors and missing fields; as text on a selected row, only through [`Theme::text_on`].
    pub error: Color,

    /// Success, and marked rows.
    pub ok: Color,

    /// Key chips, attachment chips and panel titles.
    pub chip: Color,

    /// Date bands.
    pub band: Color,

    /// What the screen fades into behind a floating panel; never a surface of its own.
    pub backdrop: Color,
}

/// The terminal's own colors, for `NO_COLOR`. A color no one can measure isn't used for text.
const TERMINAL: Theme = Theme {
    bg: Color::Reset,
    sidebar: Color::Reset,
    reader: Color::Reset,
    header: Color::Reset,
    bar: Color::Reset,
    selected: Color::Reset,
    selected_dim: Color::Reset,
    picked: Modifier::REVERSED,
    fg: Color::Reset,
    dim: Color::Reset,
    faint: Color::Reset,
    accent: Color::Reset,
    mark: Color::Reset,
    focus: Color::Reset,
    border: Color::Reset,
    unread: Color::Reset,
    flagged: Color::Yellow,
    error: Color::Red,
    ok: Color::Green,
    chip: Color::Reset,
    band: Color::Reset,
    backdrop: Color::Reset,
};

// Per thread, as only the screen's thread draws and tests must not share it.
thread_local! {
    /// The palette in use, the default one until it is set.
    static ACTIVE: Cell<Theme> = Cell::new(named(DEFAULT).unwrap_or(TERMINAL));
}

/// Sets the theme, from the next frame on.
pub fn set(theme: Theme) {
    ACTIVE.set(theme);
}

/// The active theme.
pub fn theme() -> Theme {
    ACTIVE.get()
}

/// The theme called `slug`, if there is one.
pub fn named(slug: &str) -> Option<Theme> {
    if slug == MONO {
        return Some(TERMINAL);
    }
    let found = THEMES.iter().find(|tokens| tokens.slug == slug);
    found.map(Tokens::theme)
}

/// What every theme is called.
pub fn slugs() -> impl Iterator<Item = &'static str> {
    let colored = THEMES.iter().map(|tokens| tokens.slug);
    colored.chain([MONO])
}

impl Theme {
    /// Body text on `bg`, the base style of a panel.
    pub fn base(&self, bg: Color) -> Style {
        Style::new().fg(self.fg).bg(bg)
    }

    /// `color` as text on `fill`: itself where it can be read there, else the body text's.
    pub fn text_on(&self, color: Color, fill: Color) -> Color {
        match ratio(color, fill) {
            Some(found) if found < TEXT => self.fg,
            _ => color,
        }
    }

    /// Whether a panel's background differs from the panes'.
    pub fn fills_panels(&self) -> bool {
        self.header != self.reader
    }
}

#[cfg(test)]
mod tests {
    use super::contrast::GLYPHS;
    use super::*;

    /// Every theme in color, with its name.
    fn all() -> impl Iterator<Item = (&'static str, Theme)> {
        THEMES.iter().map(|tokens| (tokens.slug, tokens.theme()))
    }

    /// Every pairing of `foregrounds` on `fills` that falls under `minimum`.
    fn failures(foregrounds: &[Color], fills: &[Color], minimum: f64) -> Vec<String> {
        let pairs = foregrounds
            .iter()
            .flat_map(|&fg| fills.iter().map(move |&fill| (fg, fill)));
        let measured = pairs.map(|(fg, fill)| (fg, fill, ratio(fg, fill).expect("RGB")));
        measured
            .filter(|&(_, _, found)| found < minimum)
            .map(|(fg, fill, found)| format!("{fg:?} on {fill:?}: {found:.2}"))
            .collect()
    }

    /// What can't be read or seen in a theme.
    fn contrast_failures(t: Theme) -> Vec<String> {
        let quiet = [
            t.bg,
            t.sidebar,
            t.reader,
            t.header,
            t.bar,
            t.band,
            t.selected_dim,
        ];
        let all = [&quiet[..], &[t.selected, t.chip]].concat();
        let error = t.text_on(t.error, t.selected);
        let mut failed = failures(&[t.fg, t.dim, t.accent, t.unread, t.ok], &all, TEXT);
        failed.extend(failures(&[t.faint, t.error], &quiet, TEXT));
        failed.extend(failures(&[error], &[t.selected], TEXT));
        failed.extend(failures(&[t.bg], &[t.accent, t.error, t.flagged], TEXT));
        let glyphs = [t.mark, t.focus, t.border, t.flagged, t.error];
        failed.extend(failures(&glyphs, &all, GLYPHS));
        failed
    }

    #[test]
    fn every_theme_is_readable_and_its_edges_can_be_seen() {
        for (slug, theme) in all() {
            assert_eq!(contrast_failures(theme), Vec::<String>::new(), "{slug}");
        }
    }

    #[test]
    fn a_panel_a_selection_and_the_canvas_have_fills_of_their_own() {
        for (slug, t) in all() {
            assert!(t.fills_panels(), "{slug}");
            assert!(t.selected != t.header && t.selected != t.bg, "{slug}");
        }
    }

    #[test]
    fn every_palette_has_its_variants() {
        for (base, sibling) in SIBLINGS {
            for slug in [base, sibling] {
                assert!(named(slug).is_some(), "{slug}");
                assert!(named(&format!("{slug}-high-contrast")).is_some(), "{slug}");
            }
        }
    }

    #[test]
    fn an_accent_too_weak_for_text_is_kept_for_glyphs() {
        let blue = named("steelbore-blue").expect("a theme");

        assert_eq!(blue.accent, blue.fg);
        assert_ne!(blue.mark, blue.fg);
    }
}
