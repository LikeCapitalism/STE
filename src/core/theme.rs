use std::sync::LazyLock;
use syntect::highlighting::{Color, Theme};
use two_face::theme::EmbeddedThemeName;

pub static THEME: LazyLock<Theme> =
    LazyLock::new(|| two_face::theme::extra().get(EmbeddedThemeName::OneHalfDark).clone());

#[derive(Debug, Clone)]
pub struct Palette {
    pub background: String,
    pub foreground: String,
    pub selection: String,
    pub line_highlight: String,
    pub gutter: String,
    pub gutter_foreground: String,
    pub caret: String,
}

impl Palette {
    pub fn from_theme(theme: &Theme) -> Self {
        let s = &theme.settings;
        let background = s.background.unwrap_or(rgb(0x28, 0x2c, 0x34));
        let foreground = s.foreground.unwrap_or(rgb(0xdc, 0xdf, 0xe4));
        Palette {
            background: hex(background),
            foreground: hex(foreground),
            selection: hex(s.selection.map(|c| blend(c, background)).unwrap_or(rgb(0x3e, 0x44, 0x51))),
            line_highlight: hex(s.line_highlight.map(|c| blend(c, background)).unwrap_or(rgb(0x2c, 0x31, 0x3c))),
            gutter: hex(s.gutter.unwrap_or(background)),
            gutter_foreground: hex(s.gutter_foreground.map(|c| blend(c, background)).unwrap_or(rgb(0x63, 0x6d, 0x83))),
            caret: hex(s.caret.unwrap_or(foreground)),
        }
    }
}

pub fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 0xff }
}

fn blend(c: Color, base: Color) -> Color {
    let a = c.a as u32;
    let mix = |fg: u8, bg: u8| ((fg as u32 * a + bg as u32 * (255 - a)) / 255) as u8;
    rgb(mix(c.r, base.r), mix(c.g, base.g), mix(c.b, base.b))
}
