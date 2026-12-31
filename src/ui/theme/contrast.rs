// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! WCAG 2.2 contrast between two colors.

use ratatui::style::Color;

/// The ratio normal-size text needs (WCAG 2.2, 1.4.3).
pub const TEXT: f64 = 4.5;

/// The ratio glyphs and edges need (WCAG 2.2, 1.4.11).
#[cfg(test)]
pub const GLYPHS: f64 = 3.0;

/// The contrast ratio between two colors; `None` for a color that is the terminal's to choose.
pub fn ratio(first: Color, second: Color) -> Option<f64> {
    let (first, second) = (luminance(first)?, luminance(second)?);
    Some((first.max(second) + 0.05) / (first.min(second) + 0.05))
}

/// The relative luminance of an RGB color.
fn luminance(color: Color) -> Option<f64> {
    let Color::Rgb(red, green, blue) = color else {
        return None;
    };
    Some(0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue))
}

/// An sRGB channel in linear light.
fn linear(channel: u8) -> f64 {
    let channel = f64::from(channel) / 255.0;
    if channel <= 0.040_45 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}
