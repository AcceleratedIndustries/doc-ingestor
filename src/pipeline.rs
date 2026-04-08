use std::fs::{self, OpenOptions};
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
    pub max_file_size: u64,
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
/// Does not follow symlinks to prevent traversal outside intended directories.
pub fn resolve_inputs(paths: &[PathBuf], recursive: bool) -> Vec<PathBuf> {
    let mut pdfs = Vec::new();

    for path in paths {
        if path.is_file() {
            if path.extension().and_then(|e| e.to_str()) == Some("pdf") {
                pdfs.push(path.clone());
            }
        } else if path.is_dir() {
            let walker = if recursive {
                WalkDir::new(path).follow_links(false)
            } else {
                WalkDir::new(path).follow_links(false).max_depth(1)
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
/// Uses only the final filename component to prevent path traversal.
fn output_path(pdf_path: &Path, output_dir: &Option<PathBuf>) -> Result<PathBuf, IngestorError> {
    let file_name = pdf_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();

    // Extract stem from the filename only (not from the full path)
    let stem = file_name
        .strip_suffix(".pdf")
        .or_else(|| file_name.strip_suffix(".PDF"))
        .unwrap_or(&file_name);

    // Reject stems containing path separators
    if stem.contains('/') || stem.contains('\\') || stem.contains('\0') {
        return Err(IngestorError::UnsafeFilename {
            name: stem.to_string(),
        });
    }

    let md_name = format!("{stem}.md");

    Ok(match output_dir {
        Some(dir) => dir.join(&md_name),
        None => pdf_path.with_file_name(&md_name),
    })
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
    // Check file size before loading into memory
    let file_size = fs::metadata(pdf_path)
        .map_err(|e| IngestorError::TextExtraction {
            path: pdf_path.to_path_buf(),
            source: anyhow::anyhow!("cannot read file metadata: {e}"),
        })?
        .len();

    if file_size > options.max_file_size {
        return Err(IngestorError::FileTooLarge {
            path: pdf_path.to_path_buf(),
            size: file_size,
            limit: options.max_file_size,
        });
    }

    // Extract
    let pages = extractor::extract_pages(pdf_path)?;
    let metadata = extractor::extract_metadata(pdf_path)?;

    // Detect structure
    let elements = structure::detect_structure(&pages, &options.structure_config);

    // Assemble markdown — use filename only in frontmatter to avoid leaking full paths
    let source_file = pdf_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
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
        let out = output_path(pdf_path, &options.output_dir)?;
        if options.overwrite {
            fs::write(&out, &md).map_err(|e| IngestorError::OutputWrite {
                path: out,
                source: e,
            })?;
        } else {
            // Atomic create-if-not-exists to avoid TOCTOU race
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&out)
                .map_err(|e| {
                    if e.kind() == std::io::ErrorKind::AlreadyExists {
                        IngestorError::OutputExists { path: out.clone() }
                    } else {
                        IngestorError::OutputWrite {
                            path: out.clone(),
                            source: e,
                        }
                    }
                })?;
            file.write_all(md.as_bytes()).map_err(|e| IngestorError::OutputWrite {
                path: out,
                source: e,
            })?;
        }
    }

    Ok(())
}
