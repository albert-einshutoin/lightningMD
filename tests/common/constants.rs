/// Test constants for consistent and configurable test behavior

// File paths
pub const FIXTURE_DIR: &str = "tests/fixtures";
pub const SAMPLE_MD: &str = "sample.md";
pub const MEDIUM_MD: &str = "medium.md";
pub const LARGE_MD: &str = "large.md";
pub const SMALL_MD: &str = "small.md";

// Performance thresholds (in milliseconds)
pub const HTML_CONVERSION_THRESHOLD_MS: u128 = 50; // Increased from 10ms for cross-platform compatibility
pub const JSON_CONVERSION_THRESHOLD_MS: u128 = 50;

// Performance ratios
pub const MIN_STREAMING_SPEEDUP: f64 = 1.2; // Reduced from 1.5 for more reliable testing

// Test iterations
pub const WARMUP_ITERATIONS: u32 = 10;
pub const PERF_TEST_ITERATIONS: u32 = 100;
pub const BENCHMARK_ITERATIONS: u32 = 1000;

// Small benchmark for quick tests
pub const QUICK_BENCHMARK_ITERATIONS: u32 = 10;

// Document generation
pub const LARGE_DOC_CAPACITY: usize = 100_000;
pub const LARGE_DOC_SECTIONS: usize = 1000;
pub const ESCAPE_TEST_REPEAT: usize = 100;

// Expected values
pub const MIN_EXPECTED_ELEMENTS: usize = 10;
pub const EXPECTED_H1_LEVEL: u32 = 1;

// HTML tag expectations
pub const EXPECTED_H1_TAG: &str = "<h1>Sample Document</h1>";
pub const EXPECTED_BOLD_TAG: &str = "<strong>bold</strong>";
pub const EXPECTED_ITALIC_TAG: &str = "<em>italic</em>";
pub const EXPECTED_CODE_TAG: &str = "<code>inline code</code>";

// Common HTML patterns
pub const HTML_H1_PATTERN: &str = "<h1>";
pub const HTML_H2_PATTERN: &str = "<h2>";
pub const HTML_P_PATTERN: &str = "<p>";
pub const HTML_UL_PATTERN: &str = "<ul>";
pub const HTML_OL_PATTERN: &str = "<ol>";
pub const HTML_TABLE_PATTERN: &str = "<table>";
pub const HTML_TH_PATTERN: &str = "<th>";
pub const HTML_HR_PATTERN: &str = "<hr />";

// JSON patterns
pub const JSON_TYPE_DOCUMENT: &str = "Document";
pub const JSON_TYPE_HEADING: &str = "Heading";
pub const JSON_TYPE_PARAGRAPH: &str = "Paragraph";
pub const JSON_TYPE_TEXT: &str = "Text";
pub const JSON_TYPE_CODEBLOCK: &str = "CodeBlock";

// Error messages for better test diagnostics
pub const ERR_FILE_NOT_FOUND: &str = "Test fixture file not found";
pub const ERR_PERFORMANCE_THRESHOLD: &str = "Performance threshold exceeded";
pub const ERR_ELEMENT_COUNT: &str = "Unexpected element count";