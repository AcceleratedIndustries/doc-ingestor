# doc-ingestor — Design Document  
  
**Project:** doc-ingestor    
**Version:** 0.1.0    
**Status:** Pre-implementation    
**Author:** Accelerated Industries  
  
-----  
  
## 1. Purpose  
  
`doc-ingestor` is a CLI tool that converts PDF documents into clean, structured Markdown. Its primary use case is preprocessing documents for LLM ingestion pipelines, RAG (retrieval-augmented generation) systems, and knowledge bases — including those built on GravityWell or the Intelligent Warehouse project.  
  
The guiding principle: **extract faithfully, never invent.** The tool is a precision instrument, not a summarizer.  
  
-----  
  
## 2. Goals and Non-Goals  
  
### Goals  
  
- Reliable text extraction from text-layer PDFs  
- Heuristic structure detection (headings, lists, tables)  
- Clean CommonMark/GFM output with optional YAML frontmatter  
- Batch processing of directories  
- Composable with Unix pipelines (`--stdout`)  
- Graceful partial failure (one bad PDF does not abort a batch)  
  
### Non-Goals  
  
- OCR of scanned/image-only PDFs (out of scope for v0.1; noted for v0.2)  
- Semantic summarization or LLM-assisted cleanup  
- GUI or web interface  
- PDF generation or editing  
  
-----  
  
## 3. Architecture  
  
### 3.1 High-Level Pipeline  
  
```  
PDF file(s)  
    │  
    ▼  
[Extractor]         lopdf → raw text + metadata per page  
    │  
    ▼  
[Structure Detector] heading / list / table heuristics  
    │  
    ▼  
[Markdown Assembler] emit GFM with frontmatter  
    │  
    ▼  
.md file(s) or stdout  
```  
  
Each stage is a pure transformation. Stages are composed in `pipeline.rs`, which owns the per-file lifecycle.  
  
### 3.2 Module Responsibilities  
  
|Module        |Responsibility                                         |  
|--------------|-------------------------------------------------------|  
|`main.rs`     |CLI argument parsing via `clap`, dispatch to pipeline  |  
|`pipeline.rs` |Per-file orchestration, error accumulation, exit code  |  
|`extractor.rs`|PDF open, page iteration, text + metadata extraction   |  
|`structure.rs`|Heading/list/table detection heuristics on raw text    |  
|`markdown.rs` |GFM assembly, frontmatter serialization, output writing|  
|`error.rs`    |Unified error types (`IngestorError`)                  |  
  
-----  
  
## 4. Extraction Details  
  
### 4.1 PDF Text Extraction  
  
Primary library: `lopdf`. It provides direct access to the content stream, allowing font size metadata to be read alongside text — critical for heading detection.  
  
Fallback: `pdf-extract` crate for PDFs where `lopdf` cannot decode the content stream cleanly.  
  
Page boundaries are tracked throughout the pipeline. Each page produces a `PageContent` struct:  
  
```rust  
struct PageContent {  
    page_num: u32,  
    lines: Vec<Line>,  
}  
  
struct Line {  
    text: String,  
    font_size: Option<f32>,  
    is_bold: Option<bool>,  
    y_position: f32,  
}  
```  
  
### 4.2 Running Header/Footer Detection  
  
Lines that appear verbatim (or near-verbatim) across 3+ consecutive pages are classified as running headers or footers and suppressed from output. Comparison is done after Unicode normalization and whitespace collapse.  
  
### 4.3 Unicode Normalization  
  
All extracted text is:  
  
1. NFC-normalized via `unicode-normalization`  
1. Ligature-expanded: ﬁ→fi, ﬂ→fl, ﬀ→ff, ﬃ→ffi, ﬄ→ffl  
1. Whitespace-collapsed: runs of spaces/tabs reduced to single space; 2+ blank lines reduced to one paragraph break  
  
-----  
  
## 5. Structure Detection  
  
### 5.1 Heading Heuristics  
  
A line is promoted to a heading if it satisfies a weighted set of signals:  
  
|Signal                                        |Weight  |  
|----------------------------------------------|--------|  
|Font size > body average + 2pt                |High    |  
|Font is bold                                  |Medium  |  
|Line length < `--max-heading-len` (default 80)|Medium  |  
|Line length > `--min-heading-len` (default 3) |Required|  
|Followed by a blank line                      |Medium  |  
|ALL CAPS                                      |Low     |  
|Ends without terminal punctuation             |Low     |  
  
Heading level (H1–H4) is assigned by relative font size. The largest detected heading size maps to H1; subsequent sizes map to H2, H3, H4 in descending order. If only one font size is present, document-title candidates (first page, large, short) are H1; remaining structural lines are H2.  
  
### 5.2 List Detection  
  
Lines beginning with common bullet characters (`•`, `-`, `*`, `–`, `▪`) or numeric patterns (`1.`, `1)`, `(1)`) are converted to GFM list items. Indentation level is preserved for nested lists.  
  
### 5.3 Table Detection  
  
Tabular content is identified by whitespace-alignment across 3+ consecutive lines sharing ≥3 column boundaries. Detected tables are emitted as GFM pipe tables. Column alignment (left/center/right) is inferred from content alignment within each column.  
  
-----  
  
## 6. Output Format  
  
### 6.1 YAML Frontmatter  
  
When enabled (default on), output begins with:  
  
```yaml  
---  
title: "Document Title"  
source_file: "path/to/original.pdf"  
page_count: 42  
extracted_at: "2026-04-02T14:30:00Z"  
author: "Jane Smith"        # if present in PDF metadata  
subject: "Q3 Report"        # if present  
keywords: ["finance", "Q3"] # if present  
---  
```  
  
Fields absent from the PDF’s metadata are omitted.  
  
### 6.2 Page Break Comments  
  
With `--page-breaks`, page transitions are marked:  
  
```markdown  
<!-- page: 2 -->  
```  
  
This allows downstream tools to recover page-level provenance for citation purposes — useful for RAG chunk attribution.  
  
### 6.3 Output File Naming  
  
Input `report.pdf` → output `report.md`, written alongside the source unless `--output-dir` is specified. Existing files are not overwritten unless `--overwrite` is passed.  
  
-----  
  
## 7. Error Handling and Exit Codes  
  
|Condition                                  |Behavior                      |Exit Code|  
|-------------------------------------------|------------------------------|---------|  
|All files succeeded                        |Normal exit                   |0        |  
|One or more files failed, some succeeded   |Log errors to stderr, continue|1        |  
|Fatal: bad arguments, unwritable output dir|Print error, abort            |2        |  
  
Per-file errors are logged via `tracing` at ERROR level and summarized at the end of a batch run:  
  
```  
[ERROR] Failed to process invoice_scan.pdf: encrypted PDF (no password provided)  
[INFO]  Processed 11/12 files successfully.  
```  
  
-----  
  
## 8. Dependencies  
  
|Crate                           |Purpose                               |Version     |  
|--------------------------------|--------------------------------------|------------|  
|`clap`                          |CLI argument parsing                  |4.x (derive)|  
|`lopdf`                         |PDF parsing and content stream access |latest      |  
|`pdf-extract`                   |Fallback text extraction              |latest      |  
|`serde` + `serde_yaml`          |YAML frontmatter serialization        |latest      |  
|`unicode-normalization`         |NFC normalization + ligature expansion|latest      |  
|`tracing` + `tracing-subscriber`|Structured logging                    |latest      |  
|`anyhow`                        |Error propagation in pipeline         |latest      |  
|`thiserror`                     |Typed errors in library code          |latest      |  
|`walkdir`                       |Directory recursion                   |latest      |  
  
-----  
  
## 9. Testing Strategy  
  
### Unit Tests  
  
- Structure detection heuristics: synthetic `Line` inputs with known expected heading levels  
- Ligature expansion: known input/output pairs  
- Table detection: whitespace-aligned text block → expected GFM table  
  
### Integration Tests  
  
- Bundled test PDFs in `tests/integration/fixtures/`:  
  - `simple_text.pdf` — basic multi-page text document  
  - `with_tables.pdf` — document with tabular data  
  - `running_headers.pdf` — document with repeated header/footer lines  
- Each fixture has a corresponding `.expected.md` snapshot  
- Test runner extracts, diffs against snapshot, fails on deviation  
  
-----  
  
## 10. Future Work (v0.2+)  
  
- **OCR fallback** — Detect image-only pages, invoke `tesseract` for text recovery  
- **DOCX input** — Accept `.docx` as an additional input format (reuse structure/markdown stages)  
- **Confidence scoring** — Emit per-section confidence metadata for downstream filtering  
- **MCP server mode** — Expose as an MCP tool for use by Claude Code and agentic pipelines  
- **Watch mode** — `--watch` flag to monitor a directory and process new PDFs as they arrive  
  
-----  
  
## 11. Integration Context  
  
Within Accelerated Industries infrastructure, `doc-ingestor` is intended to feed:  
  
- **GravityWell** — Extracted markdown can serve as the text layer alongside image embeddings for hybrid search  
- **Intelligent Warehouse MVP** — Customer-supplied spec sheets and compliance documents can be ingested and indexed  
- **PrepperPrecis** — Reference document preprocessing for RAG-augmented briefing generation  
- **inpherence cluster** — Batch runs against large document collections can be dispatched to inpherence01/02 via the Tailscale mesh  
