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
