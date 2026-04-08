use crate::extractor::PdfMetadata;
use crate::structure::Element;
use chrono::Utc;
use serde::Serialize;

#[derive(Serialize)]
struct Frontmatter {
    title: Option<String>,
    source_file: String,
    page_count: u32,
    extracted_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    keywords: Option<Vec<String>>,
}

pub fn assemble_markdown(
    elements: &[Element],
    metadata: &PdfMetadata,
    source_file: &str,
    include_frontmatter: bool,
    include_page_breaks: bool,
) -> String {
    let mut output = String::new();

    if include_frontmatter {
        output.push_str(&render_frontmatter(metadata, source_file));
    }

    let mut ordered_counter: u32 = 0;

    for element in elements {
        match element {
            Element::Heading { level, text } => {
                ordered_counter = 0;
                let hashes = "#".repeat(*level as usize);
                output.push_str(&format!("{hashes} {text}\n\n"));
            }
            Element::Paragraph(text) => {
                ordered_counter = 0;
                output.push_str(text);
                output.push_str("\n\n");
            }
            Element::ListItem { indent, text, ordered } => {
                let prefix_indent = "  ".repeat(*indent);
                if *ordered {
                    ordered_counter += 1;
                    output.push_str(&format!("{prefix_indent}{ordered_counter}. {text}\n"));
                } else {
                    ordered_counter = 0;
                    output.push_str(&format!("{prefix_indent}- {text}\n"));
                }
            }
            Element::TableRow(cells) => {
                ordered_counter = 0;
                let row = cells.iter().map(|c| format!(" {c} ")).collect::<Vec<_>>().join("|");
                output.push_str(&format!("|{row}|\n"));
            }
            Element::TableSeparator => {
                if let Some(last_line) = output.lines().last() {
                    let col_count = last_line.matches('|').count().saturating_sub(1);
                    let sep = (0..col_count).map(|_| " --- ").collect::<Vec<_>>().join("|");
                    output.push_str(&format!("|{sep}|\n"));
                }
            }
            Element::PageBreak(page_num) => {
                if include_page_breaks {
                    output.push_str(&format!("\n<!-- page: {page_num} -->\n\n"));
                }
            }
            Element::BlankLine => {
                // BlankLines are used for spacing; paragraphs/headings already add their own newlines
            }
        }
    }

    output.trim_end().to_string() + "\n"
}

fn render_frontmatter(metadata: &PdfMetadata, source_file: &str) -> String {
    let fm = Frontmatter {
        title: metadata.title.clone(),
        source_file: source_file.to_string(),
        page_count: metadata.page_count,
        extracted_at: Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        author: metadata.author.clone(),
        subject: metadata.subject.clone(),
        keywords: metadata.keywords.clone(),
    };

    let yaml = serde_yaml::to_string(&fm).unwrap_or_default();
    format!("---\n{yaml}---\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extractor::PdfMetadata;
    use crate::structure::Element;

    fn test_metadata() -> PdfMetadata {
        PdfMetadata {
            title: Some("Test Document".to_string()),
            author: Some("Alice".to_string()),
            subject: None,
            keywords: None,
            page_count: 3,
        }
    }

    #[test]
    fn test_heading_rendering() {
        let elements = vec![
            Element::Heading { level: 1, text: "Title".to_string() },
            Element::BlankLine,
            Element::Paragraph("Body text.".to_string()),
        ];
        let md = assemble_markdown(&elements, &test_metadata(), "test.pdf", false, false);
        assert!(md.contains("# Title"));
        assert!(md.contains("Body text."));
    }

    #[test]
    fn test_list_rendering() {
        let elements = vec![
            Element::ListItem { indent: 0, text: "First".to_string(), ordered: false },
            Element::ListItem { indent: 0, text: "Second".to_string(), ordered: false },
            Element::ListItem { indent: 1, text: "Nested".to_string(), ordered: false },
        ];
        let md = assemble_markdown(&elements, &test_metadata(), "test.pdf", false, false);
        assert!(md.contains("- First"));
        assert!(md.contains("- Second"));
        assert!(md.contains("  - Nested"));
    }

    #[test]
    fn test_ordered_list_rendering() {
        let elements = vec![
            Element::ListItem { indent: 0, text: "First".to_string(), ordered: true },
            Element::ListItem { indent: 0, text: "Second".to_string(), ordered: true },
        ];
        let md = assemble_markdown(&elements, &test_metadata(), "test.pdf", false, false);
        assert!(md.contains("1. First"));
        assert!(md.contains("2. Second"));
    }

    #[test]
    fn test_table_rendering() {
        let elements = vec![
            Element::TableRow(vec!["Name".to_string(), "Age".to_string()]),
            Element::TableSeparator,
            Element::TableRow(vec!["Alice".to_string(), "30".to_string()]),
        ];
        let md = assemble_markdown(&elements, &test_metadata(), "test.pdf", false, false);
        assert!(md.contains("| Name | Age |"));
        assert!(md.contains("| --- | --- |"));
        assert!(md.contains("| Alice | 30 |"));
    }

    #[test]
    fn test_frontmatter() {
        let elements = vec![Element::Paragraph("Hello.".to_string())];
        let md = assemble_markdown(&elements, &test_metadata(), "doc.pdf", true, false);
        assert!(md.starts_with("---\n"));
        assert!(md.contains("title: Test Document"));
        assert!(md.contains("source_file: doc.pdf"));
        assert!(md.contains("page_count: 3"));
        assert!(md.contains("author: Alice"));
        // subject is None, should not appear
        assert!(!md.contains("subject:"));
    }

    #[test]
    fn test_page_breaks() {
        let elements = vec![
            Element::Paragraph("Page one.".to_string()),
            Element::PageBreak(2),
            Element::Paragraph("Page two.".to_string()),
        ];
        let md = assemble_markdown(&elements, &test_metadata(), "test.pdf", false, true);
        assert!(md.contains("<!-- page: 2 -->"));
    }

    #[test]
    fn test_no_page_breaks_when_disabled() {
        let elements = vec![
            Element::Paragraph("Page one.".to_string()),
            Element::PageBreak(2),
            Element::Paragraph("Page two.".to_string()),
        ];
        let md = assemble_markdown(&elements, &test_metadata(), "test.pdf", false, false);
        assert!(!md.contains("<!-- page:"));
    }
}
