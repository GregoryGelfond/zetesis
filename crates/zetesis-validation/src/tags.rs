//! The tag line of an elenctic contract, recognized in one place so that the
//! contract reader and the checks that refuse a tag where none belongs agree.

/// A tag line, `% @tag rest`: optional space around `%`, a tag of word
/// characters joined by single hyphens, then its payload, trimmed. A leading
/// byte-order mark is ignored. Work is linear in the line.
#[must_use]
pub fn tag_line(line: &str) -> Option<(&str, &str)> {
    let line = line.strip_prefix('\u{feff}').unwrap_or(line).trim_start();
    let after = line.strip_prefix('%')?.trim_start().strip_prefix('@')?;
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut end = after.find(|c: char| !word(c)).unwrap_or(after.len());
    if end == 0 {
        return None;
    }
    while after[end..].starts_with('-') && after[end + 1..].starts_with(word) {
        end += 1 + after[end + 1..]
            .find(|c: char| !word(c))
            .unwrap_or(after.len() - end - 1);
    }
    Some((&after[..end], after[end..].trim()))
}

#[cfg(test)]
mod tests {
    use super::tag_line;

    #[test]
    fn a_tag_needs_no_space_after_the_percent_sign() {
        assert_eq!(tag_line("%@count 2"), Some(("count", "2")));
    }

    #[test]
    fn a_hyphenated_tag_is_one_tag() {
        assert_eq!(
            tag_line("  % @answer-set { a }"),
            Some(("answer-set", "{ a }"))
        );
    }

    #[test]
    fn a_hyphen_before_no_word_ends_the_tag() {
        assert_eq!(tag_line("% @answer- x"), Some(("answer", "- x")));
    }

    #[test]
    fn a_hyphenated_tag_may_end_the_line() {
        assert_eq!(tag_line("% @answer-set"), Some(("answer-set", "")));
    }

    #[test]
    fn an_at_sign_without_a_word_is_no_tag() {
        assert_eq!(tag_line("% @ count"), None);
    }
}
