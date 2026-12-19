use iced::alignment::Horizontal;
use iced::widget::{Row, tooltip};
use iced::{Element, Padding};

/// Build a horizontal `Row` whose visual child order mirrors when `is_rtl` is true.
pub fn row_dir<'a, M: 'a>(items: Vec<Element<'a, M>>, is_rtl: bool) -> Row<'a, M> {
    if is_rtl {
        Row::with_children(items.into_iter().rev())
    } else {
        Row::with_children(items)
    }
}

/// Start-edge horizontal alignment (`Left` in LTR, `Right` in RTL).
pub fn align_start(is_rtl: bool) -> Horizontal {
    if is_rtl {
        Horizontal::Right
    } else {
        Horizontal::Left
    }
}

/// End-edge horizontal alignment (`Right` in LTR, `Left` in RTL).
pub fn align_end(is_rtl: bool) -> Horizontal {
    if is_rtl {
        Horizontal::Left
    } else {
        Horizontal::Right
    }
}

/// Start/End padding that swaps left and right in RTL mode.
pub fn padding_se(top: f32, end: f32, bottom: f32, start: f32, is_rtl: bool) -> Padding {
    if is_rtl {
        Padding { top, left: end, bottom, right: start }
    } else {
        Padding { top, right: end, bottom, left: start }
    }
}

/// `cross_align` for columns whose children should hug the reading start edge.
pub fn col_align_start(is_rtl: bool) -> Horizontal {
    align_start(is_rtl)
}

/// Mirror tooltip side relative to the widget edge.
pub fn tooltip_end(is_rtl: bool) -> tooltip::Position {
    if is_rtl {
        tooltip::Position::Right
    } else {
        tooltip::Position::Left
    }
}

/// Mirror a `Horizontal` alignment value inside `text::Alignment` or similar.
pub fn text_align_start(is_rtl: bool) -> iced::alignment::Horizontal {
    align_start(is_rtl)
}

/// Enable HarfBuzz + Unicode BiDi shaping (`Shaping::Advanced`) when `s`
/// contains Arabic or other complex-script characters, keeping fast
/// `Shaping::Basic` for pure ASCII/Latin strings.
pub fn shaping_for(s: &str) -> iced::widget::text::Shaping {
    if s.chars().any(needs_advanced_shaping) {
        iced::widget::text::Shaping::Advanced
    } else {
        iced::widget::text::Shaping::Basic
    }
}

fn needs_advanced_shaping(c: char) -> bool {
    matches!(
        c as u32,
        0x0590..=0x08FF   // Hebrew, Arabic, Syriac, Arabic Supplement, Thaana, NKo, Arabic Extended-A
        | 0x0900..=0x0DFF // Indic scripts
        | 0x0E00..=0x0FFF // Thai, Lao, Tibetan
        | 0xFB1D..=0xFDFF // Hebrew / Arabic Presentation Forms-A
        | 0xFE70..=0xFEFF // Arabic Presentation Forms-B
    )
}

fn is_strong_rtl_char(c: char) -> bool {
    matches!(
        c as u32,
        0x0590..=0x08FF
        | 0xFB1D..=0xFDFF
        | 0xFE70..=0xFEFF
    )
}

fn is_strong_ltr_char(c: char) -> bool {
    if is_strong_rtl_char(c) {
        return false;
    }
    c.is_alphabetic()
}

fn first_strong_is_rtl(line: &str) -> bool {
    for c in line.chars() {
        if is_strong_rtl_char(c) {
            return true;
        }
        if is_strong_ltr_char(c) {
            return false;
        }
    }
    false
}

/// Prevent `cosmic-text 0.12` (used by `iced 0.13`) from setting
/// `start_x = bounds.width` on RTL paragraphs, which shifts Arabic labels
/// outside their `min_bounds`-sized widget boxes and clips/hides them.
///
/// Prepending LRM (`\u{200E}`) anchors every line at `x = 0.0`, while wrapping
/// RTL-leading lines in RLI…PDI (`\u{2067}…\u{2069}`) preserves full inner
/// right-to-left BiDi ordering for Arabic, parentheses, punctuation, and mixed
/// English text. Both are default-ignorable zero-width marks in `rustybuzz`.
pub fn bidi_text(s: &str) -> String {
    if !s.chars().any(needs_advanced_shaping) {
        return s.to_string();
    }
    s.split('\n')
        .map(|line| {
            if first_strong_is_rtl(line) {
                format!("\u{200E}\u{2067}{line}\u{2069}")
            } else {
                format!("\u{200E}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::text::Shaping;

    #[test]
    fn shaping_for_detects_arabic_and_mixed_strings() {
        assert_eq!(shaping_for("Hello World"), Shaping::Basic);
        assert_eq!(shaping_for("12345"), Shaping::Basic);
        assert_eq!(shaping_for("العنوان"), Shaping::Advanced);
        assert_eq!(shaping_for("Abdulqader Qawza - عبدالقادر قوزع"), Shaping::Advanced);
    }

    #[test]
    fn bidi_text_anchors_rtl_lines_at_zero() {
        assert_eq!(bidi_text("Hello"), "Hello");
        assert_eq!(bidi_text("العنوان"), "\u{200E}\u{2067}العنوان\u{2069}");
        assert_eq!(
            bidi_text("العربية (Arabic)"),
            "\u{200E}\u{2067}العربية (Arabic)\u{2069}"
        );
        assert_eq!(
            bidi_text("#قديمك_نديمك"),
            "\u{200E}\u{2067}#قديمك_نديمك\u{2069}"
        );
        assert_eq!(
            bidi_text("Abdulqader - عبدالقادر"),
            "\u{200E}Abdulqader - عبدالقادر"
        );
    }
}
