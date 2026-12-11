use std::{
    io::{self, Read},
    str,
};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct TextStats {
    pub lines: u64,
    pub words: u64,
    pub characters: u64,
}

impl TextStats {
    pub fn count(text: &str) -> Self {
        let mut counter = Counter::default();
        counter.push(text);
        counter.finish()
    }

    pub fn read(mut input: impl Read) -> io::Result<Self> {
        let mut counter = Counter::default();
        let mut buffer = [0; 8192];
        let mut pending = 0;

        loop {
            let read = match input.read(&mut buffer[pending..]) {
                Ok(0) if pending == 0 => return Ok(counter.finish()),
                Ok(0) => return Err(invalid_utf8()),
                Ok(read) => read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            };
            let len = pending + read;
            match str::from_utf8(&buffer[..len]) {
                Ok(text) => {
                    counter.push(text);
                    pending = 0;
                }
                Err(error) if error.error_len().is_none() => {
                    let end = error.valid_up_to();
                    counter.push(str::from_utf8(&buffer[..end]).expect("valid UTF-8 prefix"));
                    buffer.copy_within(end..len, 0);
                    pending = len - end;
                }
                Err(_) => return Err(invalid_utf8()),
            }
        }
    }
}

fn invalid_utf8() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "stream did not contain valid UTF-8",
    )
}

#[derive(Default)]
struct Counter {
    stats: TextStats,
    in_word: bool,
    unterminated_line: bool,
}

impl Counter {
    fn push(&mut self, text: &str) {
        for ch in text.chars() {
            self.stats.characters += 1;
            self.unterminated_line = ch != '\n';
            self.stats.lines += u64::from(!self.unterminated_line);
            let is_word_char = !ch.is_whitespace();
            self.stats.words += u64::from(is_word_char && !self.in_word);
            self.in_word = is_word_char;
        }
    }

    fn finish(mut self) -> TextStats {
        self.stats.lines += u64::from(self.unterminated_line);
        self.stats
    }
}

#[cfg(test)]
mod tests {
    use std::io::{ErrorKind, Read};

    use super::{Counter, TextStats};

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

    #[test]
    fn counts_across_read_boundaries() {
        let bytes = "hé\u{2003}😃\r\n\nlast".as_bytes();
        let input = (&bytes[..2])
            .chain(&bytes[2..5])
            .chain(&bytes[5..8])
            .chain(&bytes[8..11])
            .chain(&bytes[11..15])
            .chain(&bytes[15..]);
        assert_eq!(
            TextStats::read(input).unwrap(),
            TextStats {
                lines: 3,
                words: 3,
                characters: 11,
            }
        );
    }

    #[test]
    fn rejects_invalid_or_incomplete_utf8() {
        for suffix in [b"\xf0\x9f".as_slice(), b"\xf0\x9f!".as_slice()] {
            let input = b"valid ".as_slice().chain(suffix);
            assert_eq!(
                TextStats::read(input).unwrap_err().kind(),
                ErrorKind::InvalidData
            );
        }
    }

    #[test]
    fn counters_can_exceed_the_32_bit_limit() {
        let limit = u64::from(u32::MAX);
        let mut counter = Counter {
            stats: TextStats {
                lines: limit,
                words: limit,
                characters: limit,
            },
            ..Counter::default()
        };
        counter.push("a\nb");
        assert_eq!(
            counter.finish(),
            TextStats {
                lines: limit + 2,
                words: limit + 2,
                characters: limit + 3,
            }
        );
    }
}
