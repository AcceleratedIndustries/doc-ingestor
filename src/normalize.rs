use unicode_normalization::UnicodeNormalization;

/// Normalize extracted PDF text: NFC normalization, ligature expansion,
/// whitespace collapse, and paragraph break normalization.
pub fn normalize_text(input: &str) -> String {
    let expanded = expand_ligatures(input);
    let nfc: String = expanded.nfc().collect();
    collapse_whitespace(&nfc)
}

fn expand_ligatures(input: &str) -> String {
    input
        .replace('\u{FB01}', "fi")
        .replace('\u{FB02}', "fl")
        .replace('\u{FB00}', "ff")
        .replace('\u{FB03}', "ffi")
        .replace('\u{FB04}', "ffl")
}

fn collapse_whitespace(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut blank_line_count = 0;

    for line in input.split('\n') {
        let trimmed = collapse_horizontal_whitespace(line);
        if trimmed.is_empty() {
            blank_line_count += 1;
        } else {
            if !result.is_empty() {
                if blank_line_count > 0 {
                    // At most one blank line between paragraphs
                    result.push_str("\n\n");
                } else {
                    result.push('\n');
                }
            }
            blank_line_count = 0;
            result.push_str(&trimmed);
        }
    }
    result
}

fn collapse_horizontal_whitespace(line: &str) -> String {
    let mut result = String::with_capacity(line.len());
    let mut prev_was_space = false;
    for ch in line.chars() {
        if ch == ' ' || ch == '\t' {
            if !prev_was_space && !result.is_empty() {
                result.push(' ');
            }
            prev_was_space = true;
        } else {
            prev_was_space = false;
            result.push(ch);
        }
    }
    // Trim trailing space
    if result.ends_with(' ') {
        result.pop();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ligature_expansion() {
        assert_eq!(normalize_text("ﬁnance ﬂow"), "finance flow");
        assert_eq!(normalize_text("oﬃce eﬀect"), "office effect");
        assert_eq!(normalize_text("muﬄe"), "muffle");
    }

    #[test]
    fn test_nfc_normalization() {
        // e + combining acute accent -> é (NFC)
        let decomposed = "caf\u{0065}\u{0301}";
        let result = normalize_text(decomposed);
        assert!(result.contains("caf\u{00e9}"));
    }

    #[test]
    fn test_whitespace_collapse() {
        assert_eq!(
            normalize_text("hello   world\t\ttab"),
            "hello world tab"
        );
    }

    #[test]
    fn test_paragraph_breaks_preserved() {
        let input = "paragraph one\n\nparagraph two";
        let result = normalize_text(input);
        assert_eq!(result, "paragraph one\n\nparagraph two");
    }

    #[test]
    fn test_excessive_blank_lines_collapsed() {
        let input = "paragraph one\n\n\n\n\nparagraph two";
        let result = normalize_text(input);
        assert_eq!(result, "paragraph one\n\nparagraph two");
    }

    #[test]
    fn test_mixed_normalization() {
        let input = "The   oﬃce  ﬂoor\n\n\n\nis   clean";
        let result = normalize_text(input);
        assert_eq!(result, "The office floor\n\nis clean");
    }
}
