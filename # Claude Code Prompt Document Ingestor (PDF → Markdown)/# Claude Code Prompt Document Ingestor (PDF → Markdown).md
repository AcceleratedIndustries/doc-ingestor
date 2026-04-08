# Claude Code Prompt: Document Ingestor (PDF → Markdown)  
  
You are building a CLI tool called `doc-ingestor` in Rust. This tool converts PDF files to clean, structured Markdown. It is intended to serve as a document preprocessing pipeline for LLM ingestion, RAG systems, and knowledge bases.  
  
## Core Requirements  
  
Build a production-quality Rust CLI with the following behavior:  
  
### Input / Output  
  
- Accept one or more PDF file paths as positional arguments  
- Accept a directory as input (process all PDFs found, optionally recursive with `--recursive`)  
- Write `.md` output files alongside the source PDFs, or to a specified `--output-dir`  
- Support `--stdout` to pipe a single document to stdout  
  
### Extraction Pipeline  
  
Implement a multi-stage extraction pipeline:  
  
1. **Text extraction** — Use `pdf-extract` or `lopdf` to extract raw text, preserving page boundaries  
1. **Structure detection** — Heuristically identify headings (font size deltas, ALL CAPS lines, short lines followed by body text), lists, and code blocks  
1. **Table detection** — Detect tabular content by whitespace alignment and convert to GFM table syntax  
1. **Markdown assembly** — Emit clean CommonMark/GFM with proper heading hierarchy, fenced code blocks, and table syntax  
1. **Metadata frontmatter** — Prepend YAML frontmatter with: `title`, `source_file`, `page_count`, `extracted_at` (ISO 8601), and any PDF metadata fields present (author, subject, keywords)  
  
### CLI Interface  
  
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
  
### Error Handling  
  
- Non-fatal: log extraction failures per-file to stderr, continue processing remaining files  
- Fatal: invalid arguments, unwritable output directory  
- Exit code 0 = all files succeeded; 1 = partial failure; 2 = fatal/argument error  
  
### Quality Requirements  
  
- All text must be UTF-8 normalized  
- Strip ligatures (ﬁ → fi, ﬂ → fl, etc.)  
- Collapse excessive whitespace while preserving intentional paragraph breaks  
- Detect and skip headers/footers repeated across pages (running headers)  
- Do not hallucinate or infer content — extract only what is present  
  
## Tech Stack  
  
- Language: Rust (2021 edition)  
- PDF parsing: `lopdf` preferred; fall back to `pdf-extract` for text layer  
- CLI: `clap` v4 with derive macros  
- Serialization: `serde` + `serde_yaml` for frontmatter  
- Unicode normalization: `unicode-normalization`  
- Logging: `tracing` + `tracing-subscriber`  
  
## Project Layout  
  
```  
doc-ingestor/  
├── Cargo.toml  
├── src/  
│   ├── main.rs          # CLI entry point, argument parsing  
│   ├── pipeline.rs      # Orchestrates per-file extraction  
│   ├── extractor.rs     # PDF text + metadata extraction  
│   ├── structure.rs     # Heading/list/table detection heuristics  
│   ├── markdown.rs      # Markdown assembly and emission  
│   └── error.rs         # Error types  
└── tests/  
    └── integration/     # Test PDFs + expected .md snapshots  
```  
  
## Deliverables  
  
1. Complete, compiling Rust project  
1. `README.md` with install instructions and usage examples  
1. At least one integration test using a bundled test PDF  
  
Start by scaffolding the project with `cargo new doc-ingestor`, then implement in this order: `error.rs` → `extractor.rs` → `structure.rs` → `markdown.rs` → `pipeline.rs` → `main.rs`.  
