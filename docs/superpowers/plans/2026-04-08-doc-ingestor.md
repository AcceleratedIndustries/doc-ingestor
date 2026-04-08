# doc-ingestor Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Rust CLI tool that converts PDF files to clean, structured Markdown for LLM ingestion pipelines.

**Architecture:** Multi-stage pipeline: `pdf-extract` extracts per-page text, `lopdf` reads metadata, heuristic structure detection identifies headings/lists/tables from text patterns, and a Markdown assembler emits GFM with optional YAML frontmatter. Each stage is a pure transformation composed in `pipeline.rs`.

**Tech Stack:** Rust 2021, clap 4 (derive), pdf-extract, lopdf, serde + serde_yaml, unicode-normalization, tracing, anyhow, thiserror, walkdir, chrono

---

## File Structure

| File | Responsibility |
|---|---|
| `Cargo.toml` | Project manifest with all dependencies |
| `src/main.rs` | CLI entry point, clap argument parsing, dispatch to pipeline |
| `src/error.rs` | `IngestorError` enum with thiserror derives |
| `src/extractor.rs` | PDF text extraction (pdf-extract) + metadata (lopdf) |
| `src/normalize.rs` | Unicode NFC normalization, ligature expansion, whitespace collapse |
| `src/structure.rs` | Heading/list/table detection heuristics, running header suppression |
| `src/markdown.rs` | GFM assembly, YAML frontmatter serialization |
| `src/pipeline.rs` | Per-file orchestration, batch processing, exit code logic |
| `tests/integration/mod.rs` | Integration tests with bundled test PDFs |
| `tests/integration/fixtures/` | Test PDF files and expected Markdown snapshots |

---

### Task 1: Project Scaffold and Error Types

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `src/error.rs`

- [ ] **Step 1: Scaffold the Rust project**

Run: `cargo init --name doc-ingestor /Users/will/src/doc-ingestor`

This will create `Cargo.toml` and `src/main.rs` in the existing directory.

- [ ] **Step 2: Configure Cargo.toml with all dependencies**

Replace `Cargo.toml` with:

```toml
[package]
name = "doc-ingestor"
version = "0.1.0"
edition = "2021"
description = "Convert PDF files to clean, structured Markdown for LLM ingestion"

[dependencies]
anyhow = "1"
chrono = { version = "0.4", features = ["serde"] }
clap = { version = "4", features = ["derive"] }
lopdf = "0.34"
pdf-extract = "0.7"
serde = { version = "1", features = ["derive"] }
serde_yaml = "0.9"
thiserror = "2"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
unicode-normalization = "0.1"
walkdir = "2"
```

Note: Using `lopdf = "0.34"` and `pdf-extract = "0.7"` because `pdf-extract` depends on `lopdf` internally — we need compatible versions. The `pdf-extract` crate pins its `lopdf` dependency, so we match it to avoid duplicate versions.

- [ ] **Step 3: Create error.rs**

Create `src/error.rs`:

```rust
use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum IngestorError {
    #[error("failed to read PDF '{path}': {source}")]
    PdfRead {
        path: PathBuf,
        source: anyhow::Error,
    },

    #[error("failed to extract text from '{path}': {source}")]
    TextExtraction {
        path: PathBuf,
        source: anyhow::Error,
    },

    #[error("failed to extract metadata from '{path}': {source}")]
    MetadataExtraction {
        path: PathBuf,
        source: anyhow::Error,
    },

    #[error("failed to write output '{path}': {source}")]
    OutputWrite {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("output file already exists '{path}' (use --overwrite)")]
    OutputExists { path: PathBuf },

    #[error("--stdout requires exactly one input file")]
    StdoutMultipleFiles,
}
```

- [ ] **Step 4: Update main.rs to declare modules**

Replace `src/main.rs` with:

```rust
mod error;

fn main() {
    println!("doc-ingestor v0.1.0");
}
```

- [ ] **Step 5: Verify it compiles**

Run: `cargo build`
Expected: Compiles successfully with warnings about unused code.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml Cargo.lock src/
git commit -m "feat: scaffold project with error types"
```

---

### Task 2: Text Normalization

**Files:**
- Create: `src/normalize.rs`
- Modify: `src/main.rs` (add module declaration)

- [ ] **Step 1: Write failing tests for normalization**

Create `src/normalize.rs` with tests only:

```rust
pub fn normalize_text(input: &str) -> String {
    todo!()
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
```

- [ ] **Step 2: Add module to main.rs**

Add `mod normalize;` to `src/main.rs`:

```rust
mod error;
mod normalize;

fn main() {
    println!("doc-ingestor v0.1.0");
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test normalize`
Expected: All tests FAIL with "not yet implemented".

- [ ] **Step 4: Implement normalize_text**

Replace the `normalize_text` function in `src/normalize.rs` (keep tests):

```rust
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
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test normalize`
Expected: All 6 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/normalize.rs src/main.rs
git commit -m "feat: add text normalization (ligatures, NFC, whitespace)"
```

---

### Task 3: Data Model and Extractor

**Files:**
- Create: `src/extractor.rs`
- Modify: `src/main.rs` (add module declaration)

- [ ] **Step 1: Create extractor.rs with data model and extraction functions**

Create `src/extractor.rs`:

```rust
use std::path::Path;

use crate::error::IngestorError;
use crate::normalize::normalize_text;

/// Metadata extracted from a PDF document.
#[derive(Debug, Clone)]
pub struct PdfMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<Vec<String>>,
    pub page_count: u32,
}

/// Content of a single page.
#[derive(Debug, Clone)]
pub struct PageContent {
    pub page_num: u32,
    pub lines: Vec<Line>,
}

/// A single line of extracted text.
#[derive(Debug, Clone)]
pub struct Line {
    pub text: String,
    pub font_size: Option<f32>,
    pub is_bold: Option<bool>,
}

/// Extract per-page text from a PDF using pdf-extract.
/// Each page's text is normalized and split into lines.
pub fn extract_pages(path: &Path) -> Result<Vec<PageContent>, IngestorError> {
    let raw_pages = pdf_extract::extract_text_by_pages(path).map_err(|e| {
        IngestorError::TextExtraction {
            path: path.to_path_buf(),
            source: anyhow::anyhow!("{e}"),
        }
    })?;

    let pages = raw_pages
        .into_iter()
        .enumerate()
        .map(|(i, raw_text)| {
            let normalized = normalize_text(&raw_text);
            let lines = normalized
                .lines()
                .map(|l| Line {
                    text: l.to_string(),
                    font_size: None,
                    is_bold: None,
                })
                .collect();
            PageContent {
                page_num: (i + 1) as u32,
                lines,
            }
        })
        .collect();

    Ok(pages)
}

/// Extract metadata from a PDF using lopdf.
pub fn extract_metadata(path: &Path) -> Result<PdfMetadata, IngestorError> {
    let doc = lopdf::Document::load(path).map_err(|e| IngestorError::MetadataExtraction {
        path: path.to_path_buf(),
        source: anyhow::anyhow!("{e}"),
    })?;

    let page_count = doc.get_pages().len() as u32;

    let (title, author, subject, keywords) = extract_info_dict(&doc);

    Ok(PdfMetadata {
        title,
        author,
        subject,
        keywords,
        page_count,
    })
}

fn extract_info_dict(doc: &lopdf::Document) -> (Option<String>, Option<String>, Option<String>, Option<Vec<String>>) {
    let info_ref = match doc.trailer.get(b"Info") {
        Ok(obj) => obj,
        Err(_) => return (None, None, None, None),
    };

    let info_ref = match info_ref.as_reference() {
        Ok(r) => r,
        Err(_) => return (None, None, None, None),
    };

    let info_dict = match doc.get_object(info_ref) {
        Ok(obj) => match obj.as_dict() {
            Ok(d) => d,
            Err(_) => return (None, None, None, None),
        },
        Err(_) => return (None, None, None, None),
    };

    let get_string = |key: &[u8]| -> Option<String> {
        info_dict
            .get(key)
            .ok()
            .and_then(|obj| {
                obj.as_string().map(|s| String::from_utf8_lossy(s).to_string())
                    .or_else(|_| obj.as_name_str().map(|s| s.to_string()))
                    .ok()
            })
    };

    let title = get_string(b"Title");
    let author = get_string(b"Author");
    let subject = get_string(b"Subject");
    let keywords = get_string(b"Keywords").map(|k| {
        k.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    });

    (title, author, subject, keywords)
}
```

- [ ] **Step 2: Add module to main.rs**

```rust
mod error;
mod extractor;
mod normalize;

fn main() {
    println!("doc-ingestor v0.1.0");
}
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo build`
Expected: Compiles successfully.

- [ ] **Step 4: Commit**

```bash
git add src/extractor.rs src/main.rs
git commit -m "feat: add PDF text and metadata extraction"
```

---

### Task 4: Structure Detection — Headings

**Files:**
- Create: `src/structure.rs`
- Modify: `src/main.rs` (add module declaration)

- [ ] **Step 1: Write failing tests for heading detection**

Create `src/structure.rs` with types and tests:

```rust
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
    todo!()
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
        // Find the heading on page 2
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
```

- [ ] **Step 2: Add module to main.rs**

```rust
mod error;
mod extractor;
mod normalize;
mod structure;

fn main() {
    println!("doc-ingestor v0.1.0");
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test structure`
Expected: All tests FAIL with "not yet implemented".

- [ ] **Step 4: Implement detect_structure with heading detection**

Replace the `detect_structure` function and add helpers in `src/structure.rs` (above `#[cfg(test)]`):

```rust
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
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test structure`
Expected: All 8 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/structure.rs src/main.rs
git commit -m "feat: add heading detection heuristics"
```

---

### Task 5: Structure Detection — Lists

**Files:**
- Modify: `src/structure.rs`

- [ ] **Step 1: Write failing tests for list detection**

Add these tests to the `tests` module in `src/structure.rs`:

```rust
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
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test structure::tests::test_bullet_list`
Expected: FAIL — list items detected as paragraphs.

- [ ] **Step 3: Implement list detection**

Add this function to `src/structure.rs` (above `is_heading_candidate`):

```rust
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
    // Match: digits followed by ". " or ") "
    if let Some(pos) = trimmed.find(". ") {
        if pos > 0 && pos <= 4 && trimmed[..pos].chars().all(|c| c.is_ascii_digit()) {
            let text = trimmed[pos + 2..].trim().to_string();
            if !text.is_empty() {
                return Some((indent_level, text, true));
            }
        }
    }
    if let Some(pos) = trimmed.find(") ") {
        // "1) text" or "(1) text"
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
```

Then update the `detect_structure` function — add a list check before the heading check. Replace the body of the `while` loop (the part after `BlankLine` handling) with:

```rust
            // Check for list item first (uses raw line for indent detection)
            if let Some((indent, text, ordered)) = parse_list_item(&line.text) {
                elements.push(Element::ListItem { indent, text, ordered });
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
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test structure`
Expected: All tests PASS (heading tests + list tests).

- [ ] **Step 5: Commit**

```bash
git add src/structure.rs
git commit -m "feat: add list detection (bullet and ordered)"
```

---

### Task 6: Structure Detection — Tables

**Files:**
- Modify: `src/structure.rs`

- [ ] **Step 1: Write failing tests for table detection**

Add these tests to the `tests` module in `src/structure.rs`:

```rust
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
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test structure::tests::test_table`
Expected: FAIL.

- [ ] **Step 3: Implement table detection**

Add these functions to `src/structure.rs`:

```rust
/// Detect column boundaries from whitespace alignment across consecutive lines.
/// Returns column start positions if 3+ lines share 3+ column boundaries.
fn detect_table_columns(lines: &[&str]) -> Option<Vec<usize>> {
    if lines.len() < 3 {
        return None;
    }

    // Find positions where space-to-nonspace transitions align across all lines
    let mut column_starts: Vec<usize> = Vec::new();

    // Column 0 always starts at 0
    column_starts.push(0);

    let min_len = lines.iter().map(|l| l.len()).min().unwrap_or(0);

    // Find positions where all lines have a space->non-space transition
    for pos in 1..min_len {
        let all_aligned = lines.iter().all(|line| {
            let bytes = line.as_bytes();
            pos < bytes.len() && bytes[pos] != b' ' && pos > 0 && bytes[pos - 1] == b' '
                // Also require at least 2 spaces before (real column gap)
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
```

Now update `detect_structure` to handle tables. The strategy: before processing lines one-by-one, scan for table regions first. Replace the `detect_structure` function entirely:

```rust
pub fn detect_structure(pages: &[PageContent], config: &StructureConfig) -> Vec<Element> {
    let mut elements = Vec::new();

    for page in pages {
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

            // Check if this line is part of a table region
            if let Some((end, columns)) = table_regions.iter().find(|(_, _, start)| *start == i).map(|(end, cols, _)| (*end, cols)) {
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

            // Skip lines that are inside a table region (but not the start)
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

/// Find table regions: groups of 3+ consecutive non-blank lines with aligned columns.
/// Returns Vec<(end_index, column_positions, start_index)>.
fn find_table_regions(lines: &[Line]) -> Vec<(usize, Vec<usize>, usize)> {
    let mut regions = Vec::new();
    let mut i = 0;

    while i < lines.len() {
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

        i += 1; // skip blank line
    }

    regions
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test structure`
Expected: All tests PASS (heading + list + table).

- [ ] **Step 5: Commit**

```bash
git add src/structure.rs
git commit -m "feat: add table detection via whitespace alignment"
```

---

### Task 7: Running Header/Footer Detection

**Files:**
- Modify: `src/structure.rs`

- [ ] **Step 1: Write failing tests for running header detection**

Add these tests to `src/structure.rs`:

```rust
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
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test structure::tests::test_running`
Expected: FAIL — running headers are not yet suppressed.

- [ ] **Step 3: Implement running header/footer detection**

Add this function to `src/structure.rs`:

```rust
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
```

Now update `detect_structure` to call `find_running_headers_footers` at the top and skip suppressed lines. Add this near the start of the function, after `let mut elements = Vec::new();`:

```rust
    let suppressed = find_running_headers_footers(pages);
```

And add this check right after the `text.is_empty()` / `BlankLine` block, before the table check:

```rust
            // Skip running headers/footers
            if suppressed.contains(text) {
                i += 1;
                continue;
            }
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test structure`
Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add src/structure.rs
git commit -m "feat: detect and suppress running headers/footers"
```

---

### Task 8: Markdown Assembly

**Files:**
- Create: `src/markdown.rs`
- Modify: `src/main.rs` (add module declaration)

- [ ] **Step 1: Write failing tests for Markdown output**

Create `src/markdown.rs`:

```rust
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
    todo!()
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
```

- [ ] **Step 2: Add module to main.rs**

```rust
mod error;
mod extractor;
mod markdown;
mod normalize;
mod structure;

fn main() {
    println!("doc-ingestor v0.1.0");
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test markdown`
Expected: All tests FAIL with "not yet implemented".

- [ ] **Step 4: Implement assemble_markdown**

Replace the `assemble_markdown` function in `src/markdown.rs` (keep `Frontmatter` struct and tests):

```rust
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
                // We need to know the column count from the previous TableRow
                // Look back in the output for the last table row to count columns
                // For simplicity, count pipes in last line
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
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test markdown`
Expected: All 7 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/markdown.rs src/main.rs
git commit -m "feat: add Markdown assembly with frontmatter and GFM tables"
```

---

### Task 9: Pipeline Orchestration

**Files:**
- Create: `src/pipeline.rs`
- Modify: `src/main.rs` (add module declaration)
- Modify: `src/structure.rs` (add PageBreak emission)

- [ ] **Step 1: Add PageBreak insertion to detect_structure**

In `src/structure.rs`, update the `detect_structure` function to insert `PageBreak` elements between pages. Add this at the start of the `for page in pages` loop, before `let is_first_page`:

```rust
        // Insert page break before pages after the first
        if page.page_num > 1 {
            elements.push(Element::PageBreak(page.page_num));
        }
```

- [ ] **Step 2: Create pipeline.rs**

Create `src/pipeline.rs`:

```rust
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use tracing::{error, info};
use walkdir::WalkDir;

use crate::error::IngestorError;
use crate::extractor;
use crate::markdown;
use crate::structure::{self, StructureConfig};

/// Options controlling pipeline behavior.
#[derive(Debug, Clone)]
pub struct PipelineOptions {
    pub output_dir: Option<PathBuf>,
    pub recursive: bool,
    pub stdout: bool,
    pub include_frontmatter: bool,
    pub include_page_breaks: bool,
    pub overwrite: bool,
    pub structure_config: StructureConfig,
}

/// Result of a batch run.
pub struct BatchResult {
    pub succeeded: usize,
    pub failed: usize,
}

impl BatchResult {
    pub fn exit_code(&self) -> i32 {
        if self.failed == 0 {
            0
        } else if self.succeeded > 0 {
            1
        } else {
            2
        }
    }
}

/// Resolve input paths to a list of PDF files.
pub fn resolve_inputs(paths: &[PathBuf], recursive: bool) -> Vec<PathBuf> {
    let mut pdfs = Vec::new();

    for path in paths {
        if path.is_file() {
            if path.extension().and_then(|e| e.to_str()) == Some("pdf") {
                pdfs.push(path.clone());
            }
        } else if path.is_dir() {
            let walker = if recursive {
                WalkDir::new(path)
            } else {
                WalkDir::new(path).max_depth(1)
            };
            for entry in walker.into_iter().filter_map(|e| e.ok()) {
                let p = entry.path();
                if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("pdf") {
                    pdfs.push(p.to_path_buf());
                }
            }
        }
    }

    pdfs
}

/// Determine the output path for a given PDF.
fn output_path(pdf_path: &Path, output_dir: &Option<PathBuf>) -> PathBuf {
    let stem = pdf_path.file_stem().unwrap_or_default();
    let md_name = format!("{}.md", stem.to_string_lossy());

    match output_dir {
        Some(dir) => dir.join(&md_name),
        None => pdf_path.with_file_name(&md_name),
    }
}

/// Process a batch of input paths.
pub fn run_batch(paths: &[PathBuf], options: &PipelineOptions) -> BatchResult {
    let pdfs = resolve_inputs(paths, options.recursive);

    let mut result = BatchResult {
        succeeded: 0,
        failed: 0,
    };

    if pdfs.is_empty() {
        info!("No PDF files found.");
        return result;
    }

    if options.stdout && pdfs.len() > 1 {
        error!("--stdout requires exactly one input file, got {}", pdfs.len());
        result.failed = pdfs.len();
        return result;
    }

    // Ensure output directory exists
    if let Some(dir) = &options.output_dir {
        if let Err(e) = fs::create_dir_all(dir) {
            error!("Cannot create output directory '{}': {}", dir.display(), e);
            result.failed = pdfs.len();
            return result;
        }
    }

    for pdf in &pdfs {
        match process_single(pdf, options) {
            Ok(()) => {
                result.succeeded += 1;
                info!("Processed {}", pdf.display());
            }
            Err(e) => {
                result.failed += 1;
                error!("Failed to process {}: {}", pdf.display(), e);
            }
        }
    }

    if pdfs.len() > 1 {
        info!(
            "Processed {}/{} files successfully.",
            result.succeeded,
            result.succeeded + result.failed
        );
    }

    result
}

/// Process a single PDF file.
fn process_single(pdf_path: &Path, options: &PipelineOptions) -> Result<(), IngestorError> {
    // Check output exists before doing expensive work
    if !options.stdout {
        let out = output_path(pdf_path, &options.output_dir);
        if out.exists() && !options.overwrite {
            return Err(IngestorError::OutputExists { path: out });
        }
    }

    // Extract
    let pages = extractor::extract_pages(pdf_path)?;
    let metadata = extractor::extract_metadata(pdf_path)?;

    // Detect structure
    let elements = structure::detect_structure(&pages, &options.structure_config);

    // Assemble markdown
    let source_file = pdf_path.to_string_lossy().to_string();
    let md = markdown::assemble_markdown(
        &elements,
        &metadata,
        &source_file,
        options.include_frontmatter,
        options.include_page_breaks,
    );

    // Write output
    if options.stdout {
        print!("{md}");
    } else {
        let out = output_path(pdf_path, &options.output_dir);
        fs::write(&out, &md).map_err(|e| IngestorError::OutputWrite {
            path: out,
            source: e,
        })?;
    }

    Ok(())
}
```

- [ ] **Step 3: Add module to main.rs**

```rust
mod error;
mod extractor;
mod markdown;
mod normalize;
mod pipeline;
mod structure;

fn main() {
    println!("doc-ingestor v0.1.0");
}
```

- [ ] **Step 4: Verify it compiles**

Run: `cargo build`
Expected: Compiles successfully.

- [ ] **Step 5: Commit**

```bash
git add src/pipeline.rs src/main.rs src/structure.rs
git commit -m "feat: add pipeline orchestration with batch processing"
```

---

### Task 10: CLI Entry Point

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Implement CLI with clap**

Replace `src/main.rs`:

```rust
mod error;
mod extractor;
mod markdown;
mod normalize;
mod pipeline;
mod structure;

use std::path::PathBuf;
use std::process;

use clap::Parser;
use tracing::Level;
use tracing_subscriber::EnvFilter;

use pipeline::PipelineOptions;
use structure::StructureConfig;

/// Convert PDF files to clean, structured Markdown.
#[derive(Parser, Debug)]
#[command(name = "doc-ingestor", version, about)]
struct Cli {
    /// PDF files or directories to process
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// Write output files to this directory instead of alongside source
    #[arg(short, long)]
    output_dir: Option<PathBuf>,

    /// Recurse into subdirectories
    #[arg(short, long)]
    recursive: bool,

    /// Write to stdout (single file only)
    #[arg(long)]
    stdout: bool,

    /// Omit YAML frontmatter block
    #[arg(long)]
    no_frontmatter: bool,

    /// Insert <!-- page: N --> comments at page boundaries
    #[arg(long)]
    page_breaks: bool,

    /// Min chars for a line to be promoted to heading
    #[arg(long, default_value = "3")]
    min_heading_len: usize,

    /// Max chars for heading detection
    #[arg(long, default_value = "80")]
    max_heading_len: usize,

    /// Overwrite existing .md files
    #[arg(long)]
    overwrite: bool,

    /// Print progress to stderr
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let cli = Cli::parse();

    // Set up tracing
    let filter = if cli.verbose {
        EnvFilter::new(Level::INFO.to_string())
    } else {
        EnvFilter::new(Level::ERROR.to_string())
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();

    let options = PipelineOptions {
        output_dir: cli.output_dir,
        recursive: cli.recursive,
        stdout: cli.stdout,
        include_frontmatter: !cli.no_frontmatter,
        include_page_breaks: cli.page_breaks,
        overwrite: cli.overwrite,
        structure_config: StructureConfig {
            min_heading_len: cli.min_heading_len,
            max_heading_len: cli.max_heading_len,
        },
    };

    let result = pipeline::run_batch(&cli.paths, &options);

    process::exit(result.exit_code());
}
```

- [ ] **Step 2: Verify it compiles and help text works**

Run: `cargo build && cargo run -- --help`
Expected: Compiles and prints help text matching the spec.

- [ ] **Step 3: Commit**

```bash
git add src/main.rs
git commit -m "feat: add CLI entry point with clap argument parsing"
```

---

### Task 11: Integration Test with a Real PDF

**Files:**
- Create: `tests/integration/mod.rs`
- Create: `tests/integration_test.rs`
- Create: a test PDF via code

- [ ] **Step 1: Create a test PDF programmatically**

We need a test PDF. Rather than bundling a binary file, we'll create a simple one during the test using `lopdf`. Create `tests/integration_test.rs`:

```rust
use std::fs;
use std::path::Path;
use std::process::Command;

fn create_test_pdf(path: &Path) {
    use lopdf::dictionary;
    use lopdf::{Document, Object, Stream};

    let mut doc = Document::with_version("1.5");

    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    // Page 1 content
    let content1 = b"BT /F1 24 Tf 100 700 Td (TEST DOCUMENT) Tj ET\n\
                      BT /F1 12 Tf 100 650 Td (This is the first paragraph of the test document.) Tj ET\n\
                      BT /F1 12 Tf 100 620 Td (It has multiple lines of content.) Tj ET";
    let stream1 = Stream::new(dictionary! {}, content1.to_vec());
    let content1_id = doc.add_object(stream1);

    let page1_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => content1_id,
        "Resources" => resources_id,
    });

    // Page 2 content
    let content2 = b"BT /F1 12 Tf 100 700 Td (Second page content here.) Tj ET";
    let stream2 = Stream::new(dictionary! {}, content2.to_vec());
    let content2_id = doc.add_object(stream2);

    let page2_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => content2_id,
        "Resources" => resources_id,
    });

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page1_id.into(), page2_id.into()],
            "Count" => 2,
        }),
    );

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });

    // Add metadata
    let info_id = doc.add_object(dictionary! {
        "Title" => Object::string_literal("Test Document"),
        "Author" => Object::string_literal("Test Author"),
    });

    doc.trailer.set("Root", catalog_id);
    doc.trailer.set("Info", info_id);

    doc.save(path).expect("Failed to save test PDF");
}

#[test]
fn test_end_to_end_conversion() {
    let dir = tempfile::tempdir().unwrap();
    let pdf_path = dir.path().join("test.pdf");
    let output_dir = dir.path().join("output");
    fs::create_dir_all(&output_dir).unwrap();

    create_test_pdf(&pdf_path);

    let status = Command::new(env!("CARGO_BIN_EXE_doc-ingestor"))
        .args([
            pdf_path.to_str().unwrap(),
            "--output-dir",
            output_dir.to_str().unwrap(),
            "--overwrite",
            "--page-breaks",
        ])
        .status()
        .expect("Failed to run doc-ingestor");

    assert!(status.success(), "doc-ingestor exited with non-zero status");

    let md_path = output_dir.join("test.md");
    assert!(md_path.exists(), "Output .md file should exist");

    let content = fs::read_to_string(&md_path).unwrap();

    // Should have frontmatter
    assert!(content.starts_with("---\n"), "Should start with frontmatter");
    assert!(content.contains("page_count: 2"), "Should have page_count");

    // Should have page break comment
    assert!(content.contains("<!-- page: 2 -->"), "Should have page break");
}

#[test]
fn test_stdout_mode() {
    let dir = tempfile::tempdir().unwrap();
    let pdf_path = dir.path().join("test.pdf");
    create_test_pdf(&pdf_path);

    let output = Command::new(env!("CARGO_BIN_EXE_doc-ingestor"))
        .args([pdf_path.to_str().unwrap(), "--stdout", "--no-frontmatter"])
        .output()
        .expect("Failed to run doc-ingestor");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "stdout should contain markdown");
}

#[test]
fn test_no_overwrite_without_flag() {
    let dir = tempfile::tempdir().unwrap();
    let pdf_path = dir.path().join("test.pdf");
    create_test_pdf(&pdf_path);

    // Create existing .md file
    let md_path = dir.path().join("test.md");
    fs::write(&md_path, "existing content").unwrap();

    let status = Command::new(env!("CARGO_BIN_EXE_doc-ingestor"))
        .args([pdf_path.to_str().unwrap()])
        .status()
        .expect("Failed to run doc-ingestor");

    // Should fail (exit code 1) because file exists and --overwrite not passed
    assert!(!status.success(), "Should fail without --overwrite");

    // Original file should be untouched
    let content = fs::read_to_string(&md_path).unwrap();
    assert_eq!(content, "existing content");
}
```

- [ ] **Step 2: Add tempfile dev-dependency**

Add to `Cargo.toml` at the end:

```toml
[dev-dependencies]
tempfile = "3"
```

- [ ] **Step 3: Run integration tests**

Run: `cargo test --test integration_test`
Expected: All 3 integration tests PASS.

- [ ] **Step 4: Commit**

```bash
git add tests/ Cargo.toml Cargo.lock
git commit -m "feat: add integration tests with programmatic PDF generation"
```

---

### Task 12: Add Remote and Push

**Files:** None (git operations only)

- [ ] **Step 1: Add the GitHub remote**

Run: `git remote add origin https://github.com/AcceleratedIndustries/doc-ingestor.git`

- [ ] **Step 2: Push to remote**

Run: `git push -u origin master`

---

## Self-Review Checklist

- **Spec coverage:**
  - Text extraction (pdf-extract): Task 3
  - Metadata extraction (lopdf): Task 3
  - Unicode normalization + ligatures: Task 2
  - Heading detection: Task 4
  - List detection: Task 5
  - Table detection: Task 6
  - Running header/footer detection: Task 7
  - Markdown assembly + frontmatter: Task 8
  - Page break comments: Task 8 + Task 9
  - Pipeline orchestration + batch: Task 9
  - CLI interface: Task 10
  - Error handling + exit codes: Task 1 (error types) + Task 9 (exit codes)
  - Integration tests: Task 11
  - Output file naming + --overwrite: Task 9

- **Placeholder scan:** No TBDs, TODOs, or incomplete sections.
- **Type consistency:** `Line`, `PageContent`, `PdfMetadata`, `Element`, `StructureConfig`, `PipelineOptions` — all names consistent across tasks.
