use std::path::Path;
use std::sync::LazyLock;

use syntect::highlighting::{
    FontStyle, HighlightState, Highlighter, RangedHighlightIterator, Theme,
};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet};

use super::theme::THEME;

pub static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

pub const PLAIN_TEXT: &str = "Plain Text";

pub fn detect(file_name: Option<&str>, first_line: &str) -> &'static SyntaxReference {
    let set = &*SYNTAXES;
    file_name
        .and_then(|name| {
            let path = Path::new(name);
            let base = path.file_name()?.to_str()?;
            set.find_syntax_by_extension(base).or_else(|| {
                let ext = path.extension()?.to_str()?;
                set.find_syntax_by_extension(ext)
                    .or_else(|| set.find_syntax_by_extension(&ext.to_lowercase()))
            })
        })
        .or_else(|| set.find_syntax_by_first_line(first_line))
        .unwrap_or_else(|| set.find_syntax_plain_text())
}

pub fn by_name(name: &str) -> &'static SyntaxReference {
    SYNTAXES.find_syntax_by_name(name).unwrap_or_else(|| SYNTAXES.find_syntax_plain_text())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub len: usize,
    pub rgb: (u8, u8, u8),
    pub bold: bool,
    pub italic: bool,
}

pub struct LineHighlighter {
    syntax: &'static SyntaxReference,
    highlighter: Highlighter<'static>,
    states: Vec<(ParseState, HighlightState)>,
}

impl LineHighlighter {
    pub fn new(syntax: &'static SyntaxReference) -> Self {
        Self::with_theme(syntax, &THEME)
    }

    pub fn with_theme(syntax: &'static SyntaxReference, theme: &'static Theme) -> Self {
        let highlighter = Highlighter::new(theme);
        let initial = (
            ParseState::new(syntax),
            HighlightState::new(&highlighter, ScopeStack::new()),
        );
        LineHighlighter { syntax, highlighter, states: vec![initial] }
    }

    pub fn syntax_name(&self) -> &str {
        &self.syntax.name
    }

    pub fn is_plain_text(&self) -> bool {
        self.syntax.name == PLAIN_TEXT
    }

    pub fn highlight(&mut self, previous_state: i32, line: &str) -> (Vec<Span>, i32) {
        let (mut parse, mut highlight) = usize::try_from(previous_state)
            .ok()
            .and_then(|i| self.states.get(i))
            .unwrap_or(&self.states[0])
            .clone();

        let text = format!("{line}\n");
        let ops = parse.parse_line(&text, &SYNTAXES).unwrap_or_default();
        let utf16 = utf16_offsets(&text);
        let default_fg = self.highlighter.get_default().foreground;

        let mut spans = Vec::new();
        for (style, _, range) in
            RangedHighlightIterator::new(&mut highlight, &ops, &text, &self.highlighter)
        {
            let end = range.end.min(line.len());
            if range.start >= end {
                continue;
            }
            let bold = style.font_style.contains(FontStyle::BOLD);
            let italic = style.font_style.contains(FontStyle::ITALIC);
            if style.foreground == default_fg && !bold && !italic {
                continue;
            }
            let fg = style.foreground;
            let start = utf16[range.start];
            spans.push(Span {
                start,
                len: utf16[end] - start,
                rgb: (fg.r, fg.g, fg.b),
                bold,
                italic,
            });
        }

        let state = self.intern(parse, highlight);
        (spans, state)
    }

    fn intern(&mut self, parse: ParseState, highlight: HighlightState) -> i32 {
        let index = match self.states.iter().position(|(p, h)| *p == parse && *h == highlight) {
            Some(i) => i,
            None => {
                self.states.push((parse, highlight));
                self.states.len() - 1
            }
        };
        i32::try_from(index).unwrap_or(0)
    }
}

fn utf16_offsets(text: &str) -> Vec<usize> {
    let mut map = vec![0; text.len() + 1];
    let mut units = 0;
    for (i, ch) in text.char_indices() {
        let next = i + ch.len_utf8();
        units += ch.len_utf16();
        for slot in &mut map[i + 1..=next] {
            *slot = units;
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_by_extension_and_name() {
        assert_eq!(detect(Some("config.yml"), "").name, "YAML");
        assert_eq!(detect(Some("/a/b/main.rs"), "").name, "Rust");
        assert_eq!(detect(Some("Cargo.toml"), "").name, "TOML");
        assert_eq!(detect(Some("Dockerfile"), "").name, "Dockerfile");
        assert_eq!(detect(None, "#!/usr/bin/env python3").name, "Python");
        assert_eq!(detect(Some("README.md"), "").name, "Markdown");
        assert_eq!(detect(Some("notes"), "").name, PLAIN_TEXT);
    }

    #[test]
    fn highlights_yaml_and_carries_state() {
        let mut hl = LineHighlighter::new(detect(Some("a.yaml"), ""));
        let (spans, state) = hl.highlight(-1, "key: \"värde\" # comment");
        assert!(!spans.is_empty());
        assert!(state >= 0);
        let last = spans.last().unwrap();
        assert!(last.start + last.len <= "key: \"värde\" # comment".encode_utf16().count());
    }

    #[test]
    fn utf16_offsets_handle_multibyte() {
        let map = utf16_offsets("aé😀");
        assert_eq!(map[1], 1);
        assert_eq!(map[3], 2);
        assert_eq!(map[7], 4);
    }
}
