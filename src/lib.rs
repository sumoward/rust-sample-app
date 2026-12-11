#[derive(Debug, PartialEq, Eq)]
pub struct TextStats {
    pub lines: usize,
    pub words: usize,
    pub characters: usize,
}

impl TextStats {
    pub fn count(text: &str) -> Self {
        Self {
            lines: text.lines().count(),
            words: text.split_whitespace().count(),
            characters: text.chars().count(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TextStats;

    #[test]
    fn empty_input_has_no_lines_words_or_characters() {
        assert_eq!(
            TextStats::count(""),
            TextStats {
                lines: 0,
                words: 0,
                characters: 0,
            }
        );
    }

    #[test]
    fn counts_unicode_whitespace_and_unterminated_lines() {
        assert_eq!(
            TextStats::count("é\u{2003}猫\r\n\nlast"),
            TextStats {
                lines: 3,
                words: 3,
                characters: 10,
            }
        );
    }
}
