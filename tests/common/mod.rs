/// Common test utilities and constants
pub mod constants;

pub use constants::*;

use std::path::PathBuf;

/// Get the path to a test fixture file
pub fn fixture_path(filename: &str) -> PathBuf {
    PathBuf::from(FIXTURE_DIR).join(filename)
}

/// Get the full path to a fixture file as a string
pub fn fixture_path_str(filename: &str) -> String {
    fixture_path(filename).to_string_lossy().to_string()
}

/// Helper to normalize line endings for cross-platform tests
pub fn normalize_line_endings(text: &str) -> String {
    text.replace("\r\n", "\n")
}

/// Helper to generate large test markdown document
pub fn generate_large_markdown() -> String {
    let mut content = String::with_capacity(LARGE_DOC_CAPACITY);
    content.push_str("# Large Test Document\n\n");
    
    for i in 0..LARGE_DOC_SECTIONS {
        content.push_str(&format!("## Section {}\n\nThis is section {} with some content.\n\n", i, i));
        if i % 100 == 0 {
            content.push_str("Here's a list:\n- Item 1\n- Item 2\n- Item 3\n\n");
        }
    }
    
    content
}

/// Helper to generate escape-heavy test content
pub fn generate_escape_heavy_content() -> String {
    format!("{}",
        "# Test\n\nEvery paragraph has <tags> and \"quotes\" and 'apostrophes' and & ampersands.\n"
            .repeat(ESCAPE_TEST_REPEAT)
    )
}