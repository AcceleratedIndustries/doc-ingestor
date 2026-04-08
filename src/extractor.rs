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
    #[allow(dead_code)] // v0.2: font-aware extraction
    pub font_size: Option<f32>,
    #[allow(dead_code)] // v0.2: font-aware extraction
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
                obj.as_string().map(|s| s.to_string())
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
