//! Dracula (dark) and Alucard (Dracula's official light variant) syntax colours,
//! framed in warm stone grays borrowed from toddmoy.com.

use std::str::FromStr;
use syntect::highlighting::{
    Color, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Dark,
    Light,
}

impl Mode {
    pub fn toggled(self) -> Mode {
        match self {
            Mode::Dark => Mode::Light,
            Mode::Light => Mode::Dark,
        }
    }
}

pub type Rgb = (u8, u8, u8);

pub struct Palette {
    pub bg: Rgb,
    pub fg: Rgb,
    pub comment: Rgb,
    pub cyan: Rgb,
    pub green: Rgb,
    pub orange: Rgb,
    pub pink: Rgb,
    pub purple: Rgb,
    pub red: Rgb,
    pub yellow: Rgb,
    /// Solid canvas colour behind the window (Tailwind stone-900 / stone-100).
    pub canvas: Rgb,
}

const fn hex(v: u32) -> Rgb {
    ((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub const DRACULA: Palette = Palette {
    bg: hex(0x292524),
    fg: hex(0xF8F8F2),
    comment: hex(0x8A8079),
    cyan: hex(0x8BE9FD),
    green: hex(0x50FA7B),
    orange: hex(0xFFB86C),
    pink: hex(0xFF79C6),
    purple: hex(0xBD93F9),
    red: hex(0xFF5555),
    yellow: hex(0xF1FA8C),
    canvas: hex(0x1C1917),
};

pub const ALUCARD: Palette = Palette {
    bg: hex(0xFAFAF9),
    fg: hex(0x1F1F1F),
    comment: hex(0x78716C),
    cyan: hex(0x036A96),
    green: hex(0x14710A),
    orange: hex(0xA34D14),
    pink: hex(0xA3144D),
    purple: hex(0x644AC9),
    red: hex(0xCB3A2A),
    yellow: hex(0x846E15),
    canvas: hex(0xF5F5F4),
};

pub fn palette(mode: Mode) -> &'static Palette {
    match mode {
        Mode::Dark => &DRACULA,
        Mode::Light => &ALUCARD,
    }
}

fn c(rgb: Rgb) -> Color {
    Color { r: rgb.0, g: rgb.1, b: rgb.2, a: 255 }
}

/// Build a syntect theme from a palette, no .tmTheme file needed.
pub fn syntect_theme(p: &Palette) -> Theme {
    let rules: &[(&str, Rgb)] = &[
        ("comment, punctuation.definition.comment", p.comment),
        ("string, punctuation.definition.string", p.yellow),
        ("constant.character.escape", p.pink),
        ("constant.numeric, constant.language, constant.other", p.purple),
        ("keyword, keyword.operator, storage.modifier", p.pink),
        ("storage.type, support.type, support.class, entity.name.type, entity.name.class, entity.other.inherited-class", p.cyan),
        ("entity.name.function, support.function, variable.function, meta.function-call", p.green),
        ("variable.parameter", p.orange),
        ("variable.language", p.purple),
        ("entity.name.tag, meta.tag", p.pink),
        ("entity.other.attribute-name", p.green),
        ("entity.name.namespace, entity.name.module, support.constant", p.cyan),
        ("invalid", p.red),
    ];
    Theme {
        name: Some("Dracula".into()),
        author: None,
        settings: ThemeSettings {
            foreground: Some(c(p.fg)),
            background: Some(c(p.bg)),
            ..Default::default()
        },
        scopes: rules
            .iter()
            .map(|(sel, col)| ThemeItem {
                scope: ScopeSelectors::from_str(sel).expect("valid selector"),
                style: StyleModifier { foreground: Some(c(*col)), ..Default::default() },
            })
            .collect(),
    }
}
