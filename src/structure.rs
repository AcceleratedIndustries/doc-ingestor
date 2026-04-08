use crate::extractor::{Line, PageContent};

/// A detected structural element in the document.
#[derive(Debug, Clone, PartialEq)]
pub enum Element {
    Heading { level: u8, text: String },
    Paragraph(String),
    ListItem { indent: usize, text: String, ordered: bool },
    TableRow(Vec<String>),
    TableSeparator,
    PageBreak(u32),
    BlankLine,
}

/// Configuration for structure detection heuristics.
#[derive(Debug, Clone)]
pub struct StructureConfig {
    pub min_heading_len: usize,
    pub max_heading_len: usize,
}

impl Default for StructureConfig {
    fn default() -> Self {
        Self {
            min_heading_len: 3,
            max_heading_len: 80,
        }
    }
}

pub fn detect_structure(pages: &[PageContent], config: &StructureConfig) -> Vec<Element> {
    let mut elements = Vec::new();

    for page in pages {
        let is_first_page = page.page_num == 1;
        let lines = &page.lines;

        let mut i = 0;
        while i < lines.len() {
            let line = &lines[i];
            let text = line.text.trim();

            if text.is_empty() {
                elements.push(Element::BlankLine);
                i += 1;
                continue;
            }

            let followed_by_blank = i + 1 < lines.len() && lines[i + 1].text.trim().is_empty();

            if is_heading_candidate(text, followed_by_blank, config) {
                let level = if is_first_page && elements.iter().all(|e| !matches!(e, Element::Heading { .. })) {
                    1
                } else {
                    2
                };
                elements.push(Element::Heading {
                    level,
                    text: text.to_string(),
                });
            } else {
                elements.push(Element::Paragraph(text.to_string()));
            }

            i += 1;
        }
    }

    elements
}

fn is_heading_candidate(text: &str, followed_by_blank: bool, config: &StructureConfig) -> bool {
    let len = text.chars().count();

    // Required: length within bounds
    if len < config.min_heading_len || len > config.max_heading_len {
        return false;
    }

    // Disqualifier: ends with terminal punctuation
    if text.ends_with('.') || text.ends_with(',') || text.ends_with(';') || text.ends_with(':') {
        return false;
    }

    // Weighted scoring
    let mut score: i32 = 0;

    // High weight: ALL CAPS
    if text == text.to_uppercase() && text.chars().any(|c| c.is_alphabetic()) {
        score += 3;
    }

    // Medium weight: followed by blank line
    if followed_by_blank {
        score += 2;
    }

    // Medium weight: short line (under 60 chars)
    if len < 60 {
        score += 2;
    }

    // Low weight: no terminal punctuation (already checked as disqualifier above, so all get this)
    score += 1;

    // Threshold: need at least 3 points to qualify
    score >= 3
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_line(text: &str) -> Line {
        Line {
            text: text.to_string(),
            font_size: None,
            is_bold: None,
        }
    }

    fn make_pages(page_lines: Vec<Vec<&str>>) -> Vec<PageContent> {
        page_lines
            .into_iter()
            .enumerate()
            .map(|(i, lines)| PageContent {
                page_num: (i + 1) as u32,
                lines: lines.into_iter().map(make_line).collect(),
            })
            .collect()
    }

    #[test]
    fn test_all_caps_short_line_is_heading() {
        let pages = make_pages(vec![vec!["INTRODUCTION", "", "Some body text here."]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert_eq!(elements[0], Element::Heading { level: 1, text: "INTRODUCTION".to_string() });
    }

    #[test]
    fn test_short_line_followed_by_blank_is_heading() {
        let pages = make_pages(vec![vec!["Background", "", "The project started in 2020."]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert!(matches!(&elements[0], Element::Heading { level: _, text } if text == "Background"));
    }

    #[test]
    fn test_line_with_terminal_punctuation_is_not_heading() {
        let pages = make_pages(vec![vec!["This is a sentence.", "", "More text."]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert!(matches!(&elements[0], Element::Paragraph(_)));
    }

    #[test]
    fn test_too_long_line_is_not_heading() {
        let long = "A".repeat(81);
        let pages = make_pages(vec![vec![&long, "", "Body text."]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert!(matches!(&elements[0], Element::Paragraph(_)));
    }

    #[test]
    fn test_too_short_line_is_not_heading() {
        let pages = make_pages(vec![vec!["Hi", "", "Body text."]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert!(matches!(&elements[0], Element::Paragraph(_)));
    }

    #[test]
    fn test_first_page_heading_is_h1() {
        let pages = make_pages(vec![vec!["MAIN TITLE", "", "Body."], vec!["SECTION TWO", "", "More."]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert_eq!(elements[0], Element::Heading { level: 1, text: "MAIN TITLE".to_string() });
    }

    #[test]
    fn test_later_page_heading_is_h2() {
        let pages = make_pages(vec![vec!["MAIN TITLE", "", "Body."], vec!["SECTION TWO", "", "More."]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        let section = elements.iter().find(|e| matches!(e, Element::Heading { text, .. } if text == "SECTION TWO"));
        assert_eq!(section, Some(&Element::Heading { level: 2, text: "SECTION TWO".to_string() }));
    }

    #[test]
    fn test_body_text_is_paragraph() {
        let pages = make_pages(vec![vec!["This is a normal paragraph of text that explains things in detail."]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert!(matches!(&elements[0], Element::Paragraph(_)));
    }
}
