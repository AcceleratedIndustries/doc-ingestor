# doc-ingestor — Design Spec

**Project:** doc-ingestor
**Version:** 0.1.0
**Date:** 2026-04-08

---

## 1. Purpose

`doc-ingestor` is a Rust CLI tool that converts PDF documents into clean, structured Markdown. Primary use case: preprocessing documents for LLM ingestion pipelines, RAG systems, and knowledge bases.

Guiding principle: **extract faithfully, never invent.**

---

## 2. Goals and Non-Goals

### Goals

- Reliable text extraction from text-layer PDFs
- Heuristic structure detection (headings, lists, tables)
- Clean CommonMark/GFM output with optional YAML frontmatter
- Batch processing of directories
- Composable with Unix pipelines (`--stdout`)
- Graceful partial failure (one bad PDF does not abort a batch)

### Non-Goals

- OCR of scanned/image-only PDFs (v0.2)
- Semantic summarization or LLM-assisted cleanup
- GUI or web interface
- PDF generation or editing

---

## 3. Architecture

### 3.1 High-Level Pipeline

```
PDF file(s)
    |
    v
[Extractor]          pdf-extract for text, lopdf for metadata
    |
    v
[Structure Detector] heading / list / table heuristics (text-only in v0.1)
    |
    v
[Markdown Assembler] emit GFM with frontmatter
    |
    v
.md file(s) or stdout
```

Each stage is a pure transformation. Stages are composed in `pipeline.rs`, which owns the per-file lifecycle.

### 3.2 Module Responsibilities

| Module         | Responsibility                                          |
|----------------|---------------------------------------------------------|
| `main.rs`      | CLI argument parsing via `clap`, dispatch to pipeline   |
| `pipeline.rs`  | Per-file orchestration, error accumulation, exit code   |
| `extractor.rs` | PDF text extraction (`pdf-extract`) + metadata (`lopdf`)|
| `structure.rs` | Heading/list/table detection heuristics on raw text     |
| `markdown.rs`  | GFM assembly, frontmatter serialization, output writing |
| `error.rs`     | Unified error types (`IngestorError`)                   |

### 3.3 Extraction Strategy (v0.1)

- **Text extraction:** `pdf-extract` is the primary library. It handles content stream parsing, encoding maps, and text assembly.
- **Metadata extraction:** `lopdf` reads PDF metadata fields (title, author, subject, keywords) and page count.
- **Font metrics:** Not available in v0.1. `Line.font_size` and `Line.is_bold` are `None`. Structure detection uses text-only heuristics.
- **Swappable:** Both extractors go through a common interface so the implementation can be replaced in a future version with direct `lopdf` content stream parsing for font-aware extraction.

---

## 4. Data Model

```rust
struct PageContent {
    page_num: u32,
    lines: Vec<Line>,
}

struct Line {
    text: String,
    font_size: Option<f32>,   // None in v0.1
    is_bold: Option<bool>,    // None in v0.1
    y_position: f32,
}
```

---

## 5. Structure Detection (v0.1 — text-only heuristics)

### 5.1 Heading Detection

Without font metrics, heading detection relies on:

| Signal                                         | Weight   |
|------------------------------------------------|----------|
| ALL CAPS                                       | High     |
| Line length < `--max-heading-len` (default 80) | Medium   |
| Line length > `--min-heading-len` (default 3)  | Required |
| Followed by a blank line                       | Medium   |
| No terminal punctuation (`.`, `,`, `;`, `:`)   | Low      |

Heading level assignment:
- First-page short lines matching heading signals → H1
- Other structural lines → H2

### 5.2 List Detection

Lines beginning with bullet characters (`•`, `-`, `*`, `–`, `▪`) or numeric patterns (`1.`, `1)`, `(1)`) are converted to GFM list items. Indentation level is preserved for nested lists.

### 5.3 Table Detection

Tabular content is identified by whitespace-alignment across 3+ consecutive lines sharing 3+ column boundaries. Detected tables are emitted as GFM pipe tables.

---

## 6. Output Format

### 6.1 YAML Frontmatter

When enabled (default on), output begins with:

```yaml
---
title: "Document Title"
source_file: "path/to/original.pdf"
page_count: 42
extracted_at: "2026-04-08T14:30:00Z"
author: "Jane Smith"        # if present in PDF metadata
subject: "Q3 Report"        # if present
keywords: ["finance", "Q3"] # if present
---
```

Fields absent from the PDF metadata are omitted.

### 6.2 Page Break Comments

With `--page-breaks`:

```markdown
<!-- page: 2 -->
```

### 6.3 Output File Naming

Input `report.pdf` -> output `report.md`, written alongside the source unless `--output-dir` is specified. Existing files are not overwritten unless `--overwrite` is passed.

---

## 7. Text Normalization

1. NFC-normalized via `unicode-normalization`
2. Ligature-expanded: fi->fi, fl->fl, ff->ff, ffi->ffi, ffl->ffl
3. Whitespace-collapsed: runs of spaces/tabs reduced to single space; 2+ blank lines reduced to one paragraph break

---

## 8. Running Header/Footer Detection

Lines that appear verbatim (or near-verbatim) across 3+ consecutive pages are classified as running headers/footers and suppressed. Comparison is done after Unicode normalization and whitespace collapse.

---

## 9. CLI Interface

```
doc-ingestor [OPTIONS] <FILE|DIR>...

Options:
  -o, --output-dir <DIR>     Write output files here instead of alongside source
  -r, --recursive            Recurse into subdirectories
      --stdout               Write to stdout (single file only)
      --no-frontmatter       Omit YAML frontmatter block
      --page-breaks          Insert <!-- page: N --> comments at page boundaries
      --min-heading-len <N>  Min chars for a line to be promoted to heading [default: 3]
      --max-heading-len <N>  Max chars for heading detection [default: 80]
      --overwrite            Overwrite existing .md files
  -v, --verbose              Print progress to stderr
  -h, --help                 Print help
  -V, --version              Print version
```

---

## 10. Error Handling and Exit Codes

| Condition                                   | Behavior                       | Exit Code |
|---------------------------------------------|--------------------------------|-----------|
| All files succeeded                         | Normal exit                    | 0         |
| One or more files failed, some succeeded    | Log errors to stderr, continue | 1         |
| Fatal: bad arguments, unwritable output dir | Print error, abort             | 2         |

---

## 11. Dependencies

| Crate                            | Purpose                                |
|----------------------------------|----------------------------------------|
| `clap` 4.x (derive)             | CLI argument parsing                   |
| `pdf-extract`                    | Primary text extraction                |
| `lopdf`                          | PDF metadata extraction                |
| `serde` + `serde_yaml`          | YAML frontmatter serialization         |
| `unicode-normalization`          | NFC normalization                      |
| `tracing` + `tracing-subscriber` | Structured logging                     |
| `anyhow`                         | Error propagation in pipeline          |
| `thiserror`                      | Typed errors in library code           |
| `walkdir`                        | Directory recursion                    |
| `chrono`                         | ISO 8601 timestamps for `extracted_at` |

---

## 12. Project Layout

```
doc-ingestor/
+-- Cargo.toml
+-- src/
|   +-- main.rs          # CLI entry point, argument parsing
|   +-- pipeline.rs      # Orchestrates per-file extraction
|   +-- extractor.rs     # PDF text + metadata extraction
|   +-- structure.rs     # Heading/list/table detection heuristics
|   +-- markdown.rs      # Markdown assembly and emission
|   +-- error.rs         # Error types
+-- tests/
    +-- integration/     # Test PDFs + expected .md snapshots
```

---

## 13. Testing Strategy

### Unit Tests

- Structure detection: synthetic `Line` inputs with known expected heading levels
- Ligature expansion: known input/output pairs
- Table detection: whitespace-aligned text block -> expected GFM table
- Running header detection: repeated lines across pages

### Integration Tests

- Bundled test PDFs in `tests/integration/fixtures/`
- Each fixture has a corresponding `.expected.md` snapshot
- Test runner extracts, diffs against snapshot, fails on deviation
