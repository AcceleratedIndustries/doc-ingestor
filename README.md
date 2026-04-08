# doc-ingestor

Convert PDF files to clean, structured Markdown for LLM ingestion pipelines, RAG systems, and knowledge bases.

## Install

```bash
cargo install --path .
```

## Usage

```bash
# Convert a single PDF
doc-ingestor report.pdf

# Convert to stdout
doc-ingestor report.pdf --stdout

# Process a directory recursively, output to a specific folder
doc-ingestor ./documents/ --recursive --output-dir ./markdown/

# Skip frontmatter, add page break markers
doc-ingestor report.pdf --no-frontmatter --page-breaks --overwrite
```

## Options

```
doc-ingestor [OPTIONS] <PATHS>...

Arguments:
  <PATHS>...  PDF files or directories to process

Options:
  -o, --output-dir <DIR>           Write output files here instead of alongside source
  -r, --recursive                  Recurse into subdirectories
      --stdout                     Write to stdout (single file only)
      --no-frontmatter             Omit YAML frontmatter block
      --page-breaks                Insert <!-- page: N --> comments at page boundaries
      --min-heading-len <N>        Min chars for heading detection [default: 3]
      --max-heading-len <N>        Max chars for heading detection [default: 80]
      --overwrite                  Overwrite existing .md files
      --max-file-size <BYTES>      Maximum input file size [default: 500MB]
  -v, --verbose                    Print progress to stderr
  -h, --help                       Print help
  -V, --version                    Print version
```

## Output

Each PDF produces a Markdown file with optional YAML frontmatter:

```yaml
---
title: "Document Title"
source_file: "report.pdf"
page_count: 12
extracted_at: "2026-04-08T14:30:00Z"
author: "Jane Smith"
---
```

The tool detects and converts:
- **Headings** via text-only heuristics (ALL CAPS, short lines, blank-line followers)
- **Lists** (bullet and ordered, with nesting)
- **Tables** (whitespace-aligned columns to GFM pipe tables)
- **Running headers/footers** are detected and suppressed

All text is NFC-normalized with ligature expansion (fi, fl, ff, ffi, ffl) and whitespace collapse.

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | All files processed successfully |
| 1 | One or more files failed (partial success) |
| 2 | Fatal error (bad arguments, unwritable output) |

## Limitations (v0.1)

- Text-layer PDFs only (no OCR for scanned documents)
- No font-size-based heading detection (planned for v0.2)
- Structure heuristics are best-effort for common document layouts
