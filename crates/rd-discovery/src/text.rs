//! Turning a position in a file's text into the line number Evidence quotes.

/// The 1-based line on which `needle` first appears, if it appears at all.
///
/// Evidence is meant to be checkable by a human opening the file, so a rule that fired on
/// `<OutputType>` points at the line carrying it. When the token cannot be located — an encoding
/// we re-serialized, a value spread across lines — the caller falls back to whole-file evidence
/// rather than guessing a line.
pub fn line_of(text: &str, needle: &str) -> Option<u32> {
    let offset = text.find(needle)?;
    Some(1 + text[..offset].bytes().filter(|b| *b == b'\n').count() as u32)
}

#[cfg(test)]
mod tests {
    use super::line_of;

    #[test]
    fn reports_one_based_lines() {
        assert_eq!(line_of("a\nb\nc", "a"), Some(1));
        assert_eq!(line_of("a\nb\nc", "c"), Some(3));
        assert_eq!(line_of("a\nb\nc", "z"), None);
    }
}
