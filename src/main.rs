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
