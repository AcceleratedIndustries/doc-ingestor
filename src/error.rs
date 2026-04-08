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
