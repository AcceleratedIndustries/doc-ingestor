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

/// Detect column boundaries from whitespace alignment across consecutive lines.
/// Returns column start positions if 3+ lines share 3+ column boundaries.
fn detect_table_columns(lines: &[&str]) -> Option<Vec<usize>> {
    if lines.len() < 3 {
        return None;
    }

    let mut column_starts: Vec<usize> = Vec::new();
    column_starts.push(0);

    let min_len = lines.iter().map(|l| l.len()).min().unwrap_or(0);

    for pos in 1..min_len {
        let all_aligned = lines.iter().all(|line| {
            let bytes = line.as_bytes();
            pos < bytes.len() && bytes[pos] != b' ' && pos > 0 && bytes[pos - 1] == b' '
                && (pos >= 2 && bytes[pos - 2] == b' ')
        });
        if all_aligned {
            column_starts.push(pos);
        }
    }

    if column_starts.len() >= 3 {
        Some(column_starts)
    } else {
        None
    }
}

/// Split a line into cells based on column positions.
fn split_into_cells(line: &str, columns: &[usize]) -> Vec<String> {
    let mut cells = Vec::new();
    for (i, &start) in columns.iter().enumerate() {
        let end = if i + 1 < columns.len() {
            columns[i + 1]
        } else {
            line.len()
        };
        let cell = if start < line.len() {
            let actual_end = end.min(line.len());
            line[start..actual_end].trim().to_string()
        } else {
            String::new()
        };
        cells.push(cell);
    }
    cells
}

/// Find table regions: groups of 3+ consecutive non-blank lines with aligned columns.
/// Returns Vec<(end_index, column_positions, start_index)>.
fn find_table_regions(lines: &[Line]) -> Vec<(usize, Vec<usize>, usize)> {
    let mut regions = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        // Skip blank lines
        if lines[i].text.trim().is_empty() {
            i += 1;
            continue;
        }

        // Collect consecutive non-blank lines
        let start = i;
        while i < lines.len() && !lines[i].text.trim().is_empty() {
            i += 1;
        }
        let end = i;

        if end - start >= 3 {
            let text_lines: Vec<&str> = lines[start..end].iter().map(|l| l.text.as_str()).collect();
            if let Some(columns) = detect_table_columns(&text_lines) {
                regions.push((end, columns, start));
            }
        }
    }

    regions
}

/// Find lines that appear on 3+ consecutive pages in the first or last line positions.
/// Returns the set of normalized strings to suppress.
fn find_running_headers_footers(pages: &[PageContent]) -> std::collections::HashSet<String> {
    use std::collections::HashMap;

    let mut first_lines: HashMap<String, Vec<u32>> = HashMap::new();
    let mut last_lines: HashMap<String, Vec<u32>> = HashMap::new();

    for page in pages {
        let non_blank: Vec<&Line> = page.lines.iter().filter(|l| !l.text.trim().is_empty()).collect();
        if let Some(first) = non_blank.first() {
            let normalized = first.text.trim().to_string();
            first_lines.entry(normalized).or_default().push(page.page_num);
        }
        if let Some(last) = non_blank.last() {
            let normalized = last.text.trim().to_string();
            last_lines.entry(normalized).or_default().push(page.page_num);
        }
    }

    let mut suppressed = std::collections::HashSet::new();

    let has_consecutive_run = |page_nums: &[u32]| -> bool {
        if page_nums.len() < 3 {
            return false;
        }
        let mut consecutive = 1;
        for window in page_nums.windows(2) {
            if window[1] == window[0] + 1 {
                consecutive += 1;
                if consecutive >= 3 {
                    return true;
                }
            } else {
                consecutive = 1;
            }
        }
        false
    };

    for (text, pages) in first_lines {
        if has_consecutive_run(&pages) {
            suppressed.insert(text);
        }
    }
    for (text, pages) in last_lines {
        if has_consecutive_run(&pages) {
            suppressed.insert(text);
        }
    }

    suppressed
}

pub fn detect_structure(pages: &[PageContent], config: &StructureConfig) -> Vec<Element> {
    let mut elements = Vec::new();
    let suppressed = find_running_headers_footers(pages);

    for page in pages {
        // Insert page break before pages after the first
        if page.page_num > 1 {
            elements.push(Element::PageBreak(page.page_num));
        }

        let is_first_page = page.page_num == 1;
        let lines = &page.lines;

        // Pre-detect table regions
        let table_regions = find_table_regions(lines);

        let mut i = 0;
        while i < lines.len() {
            let line = &lines[i];
            let text = line.text.trim();

            if text.is_empty() {
                elements.push(Element::BlankLine);
                i += 1;
                continue;
            }

            // Skip running headers/footers
            if suppressed.contains(text) {
                i += 1;
                continue;
            }

            // Check if this line starts a table region
            if let Some((end, columns, _start)) = table_regions.iter().find(|(_end, _cols, start)| *start == i).map(|(end, cols, start)| (*end, cols, *start)) {
                for j in i..end {
                    let cells = split_into_cells(&lines[j].text, columns);
                    elements.push(Element::TableRow(cells));
                    if j == i {
                        elements.push(Element::TableSeparator);
                    }
                }
                i = end;
                continue;
            }

            // Skip lines inside a table region (shouldn't happen if we jump past tables above, but safety check)
            if table_regions.iter().any(|(end, _, start)| i > *start && i < *end) {
                i += 1;
                continue;
            }

            // Check for list item (uses raw line for indent)
            if let Some((indent, item_text, ordered)) = parse_list_item(&line.text) {
                elements.push(Element::ListItem { indent, text: item_text, ordered });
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

/// Try to parse a line as a list item. Returns (indent_level, text, ordered) if it matches.
fn parse_list_item(raw_line: &str) -> Option<(usize, String, bool)> {
    let indent_chars = raw_line.len() - raw_line.trim_start().len();
    let indent_level = indent_chars / 2; // 2 spaces per indent level
    let trimmed = raw_line.trim_start();

    // Unordered: •, -, *, –, ▪ followed by space
    for prefix in &["\u{2022} ", "- ", "* ", "\u{2013} ", "\u{25AA} "] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            let text = rest.trim().to_string();
            if !text.is_empty() {
                return Some((indent_level, text, false));
            }
        }
    }

    // Ordered: "1." or "1)" or "(1)" followed by space
    if let Some(pos) = trimmed.find(". ") {
        if pos > 0 && pos <= 4 && trimmed[..pos].chars().all(|c| c.is_ascii_digit()) {
            let text = trimmed[pos + 2..].trim().to_string();
            if !text.is_empty() {
                return Some((indent_level, text, true));
            }
        }
    }
    if let Some(pos) = trimmed.find(") ") {
        let num_part = if trimmed.starts_with('(') {
            &trimmed[1..pos]
        } else {
            &trimmed[..pos]
        };
        if !num_part.is_empty() && num_part.len() <= 4 && num_part.chars().all(|c| c.is_ascii_digit()) {
            let text = trimmed[pos + 2..].trim().to_string();
            if !text.is_empty() {
                return Some((indent_level, text, true));
            }
        }
    }

    None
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

    // Medium weight: short line (under 40 chars — shorter threshold reduces false positives)
    if len < 40 {
        score += 2;
    }

    // Low weight: no terminal punctuation (already checked as disqualifier above, so all get this)
    score += 1;

    // Threshold: need at least 4 points to qualify (ALL CAPS alone qualifies; short+blank alone does not)
    score >= 4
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

    #[test]
    fn test_bullet_list_dash() {
        let pages = make_pages(vec![vec!["- First item", "- Second item"]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert_eq!(elements[0], Element::ListItem { indent: 0, text: "First item".to_string(), ordered: false });
        assert_eq!(elements[1], Element::ListItem { indent: 0, text: "Second item".to_string(), ordered: false });
    }

    #[test]
    fn test_bullet_list_bullet_char() {
        let pages = make_pages(vec![vec!["\u{2022} Bullet point"]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert_eq!(elements[0], Element::ListItem { indent: 0, text: "Bullet point".to_string(), ordered: false });
    }

    #[test]
    fn test_ordered_list() {
        let pages = make_pages(vec![vec!["1. First", "2. Second", "3. Third"]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert_eq!(elements[0], Element::ListItem { indent: 0, text: "First".to_string(), ordered: true });
        assert_eq!(elements[1], Element::ListItem { indent: 0, text: "Second".to_string(), ordered: true });
    }

    #[test]
    fn test_ordered_list_paren() {
        let pages = make_pages(vec![vec!["1) First item", "(2) Second item"]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert_eq!(elements[0], Element::ListItem { indent: 0, text: "First item".to_string(), ordered: true });
        assert_eq!(elements[1], Element::ListItem { indent: 0, text: "Second item".to_string(), ordered: true });
    }

    #[test]
    fn test_nested_list() {
        let pages = make_pages(vec![vec!["- Top level", "  - Nested item"]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        assert_eq!(elements[0], Element::ListItem { indent: 0, text: "Top level".to_string(), ordered: false });
        assert_eq!(elements[1], Element::ListItem { indent: 1, text: "Nested item".to_string(), ordered: false });
    }

    #[test]
    fn test_table_detection() {
        let pages = make_pages(vec![vec![
            "Name        Age    City",
            "Alice       30     Seattle",
            "Bob         25     Portland",
            "Charlie     35     Denver",
        ]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        // Should detect as table rows
        assert!(matches!(&elements[0], Element::TableRow(_)));
        if let Element::TableRow(cells) = &elements[0] {
            assert_eq!(cells.len(), 3);
            assert_eq!(cells[0], "Name");
            assert_eq!(cells[1], "Age");
            assert_eq!(cells[2], "City");
        }
    }

    #[test]
    fn test_non_table_lines() {
        // Only 2 aligned lines — below the 3-line threshold
        let pages = make_pages(vec![vec![
            "Name        Age",
            "Alice       30",
        ]]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        // Should NOT be detected as table
        assert!(!matches!(&elements[0], Element::TableRow(_)));
    }

    #[test]
    fn test_running_header_suppressed() {
        let pages = make_pages(vec![
            vec!["Company Report 2026", "", "Page one content."],
            vec!["Company Report 2026", "", "Page two content."],
            vec!["Company Report 2026", "", "Page three content."],
        ]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        // "Company Report 2026" should be suppressed (appears on 3+ pages)
        let has_header = elements.iter().any(|e| match e {
            Element::Heading { text, .. } | Element::Paragraph(text) => text == "Company Report 2026",
            _ => false,
        });
        assert!(!has_header, "Running header should be suppressed");
    }

    #[test]
    fn test_running_footer_suppressed() {
        let pages = make_pages(vec![
            vec!["Content one.", "", "Confidential"],
            vec!["Content two.", "", "Confidential"],
            vec!["Content three.", "", "Confidential"],
        ]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        let has_footer = elements.iter().any(|e| match e {
            Element::Paragraph(text) => text == "Confidential",
            _ => false,
        });
        assert!(!has_footer, "Running footer should be suppressed");
    }

    #[test]
    fn test_non_running_header_preserved() {
        // Only appears on 2 pages — below threshold
        let pages = make_pages(vec![
            vec!["Repeated Line", "", "Content."],
            vec!["Repeated Line", "", "More content."],
        ]);
        let config = StructureConfig::default();
        let elements = detect_structure(&pages, &config);
        let has_line = elements.iter().any(|e| match e {
            Element::Heading { text, .. } | Element::Paragraph(text) => text == "Repeated Line",
            _ => false,
        });
        assert!(has_line, "Line on only 2 pages should be preserved");
    }
}
