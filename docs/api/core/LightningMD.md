# LightningMD Class

**Main entry point for Markdown processing with LightningMD**

```rust
pub struct LightningMD { /* private fields */ }
```

The `LightningMD` struct is the primary interface for all Markdown processing operations. It provides a high-level API for parsing, rendering, and analyzing Markdown content with built-in security, performance optimization, and extensibility features.

---

## 🏗️ Constructors

### `new() -> Self`

Creates a new LightningMD instance with default options.

```rust
use lightning_md::LightningMD;

let lmd = LightningMD::new();
```

**Default configuration:**
- Tables: ✅ Enabled
- Footnotes: ✅ Enabled  
- Strikethrough: ✅ Enabled
- Task lists: ✅ Enabled
- Smart punctuation: ✅ Enabled
- Math: ✅ Enabled
- Security mode: Safe

### `with_options(options: ParserOptions) -> Self`

Creates a new instance with custom parser options.

```rust
use lightning_md::{LightningMD, ParserOptions, SecurityMode};

let options = ParserOptions {
    math: true,
    security_mode: SecurityMode::Strict,
    footnotes: false,
    ..Default::default()
};

let lmd = LightningMD::with_options(options);
```

### Preset Constructors

#### `blog() -> Self`
Blog-optimized configuration with enhanced formatting.

```rust
let blog_lmd = LightningMD::blog();
// Includes: GFM features, math, smart quotes, emoji support
```

#### `docs() -> Self`  
Documentation-optimized with full feature set.

```rust
let docs_lmd = LightningMD::docs();
// Includes: All features, high security, table of contents generation
```

#### `github() -> Self`
GitHub-compatible Markdown processing.

```rust
let github_lmd = LightningMD::github();
// Includes: GFM spec compliance, GitHub-specific features
```

---

## 📝 Core Processing Methods

### `to_html(&self, markdown: &str) -> LMDResult<String>`

Converts Markdown to HTML using the fast streaming renderer.

```rust
let lmd = LightningMD::new();
let html = lmd.to_html("# Hello **World**").unwrap();
assert_eq!(html, "<h1>Hello <strong>World</strong></h1>");
```

**Performance:** 3-5x faster than AST-based rendering for simple HTML output.

**Features:**
- ✅ Full CommonMark compliance
- ✅ GitHub Flavored Markdown
- ✅ Math support ($...$, $$...$$)
- ✅ Automatic HTML escaping
- ✅ XSS protection

### `to_html_with_ast(&self, markdown: &str) -> LMDResult<String>`

Converts Markdown to HTML via AST (slower but supports plugins).

```rust
let lmd = LightningMD::new();
let html = lmd.to_html_with_ast("# Title").unwrap();
```

**Use when:**
- Plugin processing required
- Custom AST manipulation needed
- Complex document analysis

### `to_json(&self, markdown: &str) -> LMDResult<String>`

Converts Markdown to JSON AST representation.

```rust
let lmd = LightningMD::new();
let json = lmd.to_json("**bold**").unwrap();
println!("{}", json);
// Output: {"type":"Document","children":[...]}
```

**Use cases:**
- AST inspection and analysis
- Custom rendering pipelines
- Debugging parser behavior
- Content management systems

### `parse(&self, markdown: &str) -> LMDResult<AstNode>`

Parses Markdown into AST object for direct manipulation.

```rust
use lightning_md::{LightningMD, AstNode};

let lmd = LightningMD::new();
let ast = lmd.parse("# Title\n\nParagraph").unwrap();

if let AstNode::Document { children } = ast {
    println!("Document has {} top-level elements", children.len());
}
```

**AST Node Types:**
- `Document`, `Heading`, `Paragraph`
- `Text`, `Strong`, `Emphasis`
- `Code`, `CodeBlock`
- `Link`, `Image`
- `List`, `ListItem`
- `Table`, `TableRow`, `TableCell`
- `InlineMath`, `DisplayMath` (LaTeX)
- `HtmlBlock`, `HtmlInline`

---

## 🛡️ Security Methods

### `to_html_secure(&self, markdown: &str) -> LMDResult<(String, SecurityReport)>`

Processes Markdown with comprehensive security analysis.

```rust
let lmd = LightningMD::new();
let (html, report) = lmd.to_html_secure(
    "# Title\n\n<script>alert('xss')</script>"
).unwrap();

println!("Blocked {} violations", report.total_violations);
for violation in &report.violations_by_type {
    println!("  {}: {}", violation.0, violation.1);
}
```

**Security Features:**
- ✅ XSS prevention
- ✅ Dangerous URL blocking
- ✅ HTML sanitization
- ✅ Content Security Policy support
- ✅ Detailed violation reporting

### `to_html_with_sandbox(&self, markdown: &str, config: SandboxConfig) -> LMDResult<(String, SecurityReport)>`

Processes content with custom sandbox configuration.

```rust
use lightning_md::{LightningMD, SandboxConfig};

let lmd = LightningMD::new();
let sandbox_config = SandboxConfig {
    allow_html: false,
    allowed_schemes: vec!["https".to_string()],
    max_url_length: 1000,
    ..SandboxConfig::strict()
};

let (html, report) = lmd.to_html_with_sandbox(
    "Untrusted [link](javascript:alert())",
    sandbox_config
).unwrap();
```

---

## 📊 Analysis Methods

### `analyze_document(&self, markdown: &str) -> LMDResult<DocumentAnalysis>`

Performs comprehensive document analysis.

```rust
let lmd = LightningMD::new();
let analysis = lmd.analyze_document(r#"
# Document Title

This document has multiple sections.

## Section 1
Content with [link](https://example.com).

## Section 2
More content with math: $E = mc^2$.
"#).unwrap();

// Metrics
println!("Words: {}", analysis.metrics.word_count);
println!("Reading time: {} min", analysis.metrics.reading_time_minutes);
println!("Complexity: {}", analysis.metrics.complexity_score);

// Structure
println!("Headings: {}", analysis.structure.headings.len());
println!("Max depth: {}", analysis.structure.depth_analysis.max_heading_depth);

// Content
println!("Links: {}", analysis.extracted_content.links.len());
println!("Images: {}", analysis.extracted_content.images.len());

// Insights
println!("Readability: {}", analysis.insights.readability_score);
println!("SEO score: {}", analysis.insights.seo_analysis.heading_structure_score);
```

### `analyze_document_with_options(&self, markdown: &str, options: AnalysisOptions) -> LMDResult<DocumentAnalysis>`

Analysis with custom options.

```rust
use lightning_md::{LightningMD, AnalysisOptions};

let options = AnalysisOptions {
    extract_headings: true,
    extract_links: true,
    calculate_reading_time: true,
    generate_toc: true,
    check_accessibility: true,
    ..Default::default()
};

let analysis = lmd.analyze_document_with_options(markdown, options).unwrap();
```

---

## 🔄 Conversion Methods

### `html_to_markdown(&self, html: &str) -> LMDResult<String>`

Converts HTML back to Markdown.

```rust
let lmd = LightningMD::new();
let html = "<h1>Title</h1><p><strong>Bold</strong> text</p>";
let markdown = lmd.html_to_markdown(html).unwrap();
// Output: "# Title\n\n**Bold** text"
```

### `html_to_markdown_with_options(&self, html: &str, options: ConversionOptions) -> LMDResult<String>`

HTML to Markdown conversion with custom options.

```rust
use lightning_md::ConversionOptions;

let options = ConversionOptions {
    preserve_whitespace: true,
    convert_relative_urls: true,
    base_url: Some("https://example.com".to_string()),
    ignore_images: false,
    custom_rules: HashMap::new(),
};

let markdown = lmd.html_to_markdown_with_options(html, options).unwrap();
```

---

## 🔌 Plugin Methods

### `register_plugin<P>(&mut self, plugin: P) -> LMDResult<()>`

Registers a plugin with the processing pipeline.

```rust
use lightning_md::{LightningMD, EmojiPlugin};

let mut lmd = LightningMD::new();
let emoji_plugin = EmojiPlugin::new();
lmd.register_plugin(emoji_plugin).unwrap();
```

### `configure_plugin(&mut self, name: &str, config: PluginConfig) -> LMDResult<()>`

Configures a registered plugin.

```rust
use lightning_md::PluginConfig;

let config = PluginConfig {
    enabled: true,
    settings: HashMap::from([
        ("max_replacements".to_string(), serde_json::json!(100))
    ]),
    priority: None,
};

lmd.configure_plugin("emoji_replacer", config).unwrap();
```

### `to_html_with_plugins(&mut self, markdown: &str) -> LMDResult<String>`

Processes Markdown through the plugin pipeline.

```rust
let html = lmd.to_html_with_plugins("Hello :) world!").unwrap();
// With emoji plugin: "Hello 😊 world!"
```

### `get_plugin_report(&self) -> PluginRegistryReport`

Gets detailed plugin status and statistics.

```rust
let report = lmd.get_plugin_report();
println!("Active plugins: {}", report.enabled_plugins);
println!("Total executions: {}", report.total_executions);
println!("{}", report.format_report());
```

---

## ⚡ Performance Methods

### `to_html_optimized(&self, markdown: &str) -> LMDResult<String>`

Memory-optimized HTML conversion using object pools.

```rust
let lmd = LightningMD::new();
let html = lmd.to_html_optimized("Large document...").unwrap();
```

**Optimizations:**
- ✅ Memory pooling
- ✅ SIMD text processing
- ✅ Reduced allocations
- ✅ Improved cache locality

### `batch_process_parallel(&self, contents: Vec<String>) -> LMDResult<ParallelProcessingResult>`

Parallel batch processing for multiple documents.

```rust
let contents = vec![
    "# Doc 1".to_string(),
    "# Doc 2".to_string(),
    "# Doc 3".to_string(),
];

let result = lmd.batch_process_parallel(contents).unwrap();
println!("Processed {} documents in {:?}", 
    result.results.len(), 
    result.total_duration
);
println!("Throughput: {:.1} docs/sec", result.stats.throughput);
```

### `get_memory_stats(&self) -> PoolStatsSummary`

Gets memory pool utilization statistics.

```rust
let stats = lmd.get_memory_stats();
println!("Hit rate: {:.1}%", stats.overall_hit_rate() * 100.0);
println!("Memory saved: {} MB", stats.estimated_memory_saved() / 1024 / 1024);
```

### `generate_memory_efficiency_report(&self) -> MemoryEfficiencyReport`

Generates comprehensive memory efficiency analysis.

```rust
let report = lmd.generate_memory_efficiency_report();
println!("{}", report.format_report());
```

---

## 🔧 Configuration Methods

### `options(&self) -> &ParserOptions`

Gets current parser options.

```rust
let options = lmd.options();
println!("Math enabled: {}", options.math);
println!("Security mode: {:?}", options.security_mode);
```

### `security_config(&self) -> &SecurityConfig`

Gets current security configuration.

```rust
let security = lmd.security_config();
println!("HTML allowed: {}", security.allow_html);
```

---

## 🧪 CommonMark Compliance

### `with_commonmark_compliance(level: ComplianceLevel) -> Self`

Creates instance with specific CommonMark compliance level.

```rust
use lightning_md::{LightningMD, ComplianceLevel};

let lmd = LightningMD::with_commonmark_compliance(ComplianceLevel::Full);
```

**Compliance Levels:**
- `Basic` - Current implementation
- `Full` - CommonMark 0.31.2 specification
- `GfmExtended` - GitHub Flavored Markdown

### `run_commonmark_compliance_test(&self) -> LMDResult<ComplianceReport>`

Runs comprehensive CommonMark compliance tests.

```rust
let report = lmd.run_commonmark_compliance_test().unwrap();
println!("Compliance: {:.1}%", report.compliance_percentage);
println!("Passed: {}/{}", report.passed_tests, report.total_tests);

if report.compliance_percentage >= 100.0 {
    println!("🎉 FULL COMMONMARK COMPLIANCE ACHIEVED!");
}
```

### `validate_commonmark(&self, markdown: &str) -> LMDResult<ComplianceTestResult>`

Validates specific Markdown against CommonMark specification.

```rust
let result = lmd.validate_commonmark("**bold** *italic*").unwrap();
if result.passed {
    println!("✅ Markdown is CommonMark compliant");
} else {
    println!("❌ Issues: {:?}", result.error_message);
}
```

---

## 💾 Memory Management

### `clear_memory_pools(&self)`

Clears all memory pools to free memory.

```rust
lmd.clear_memory_pools();
```

**Use when:**
- Long-running applications
- After processing large batches
- Memory pressure situations

---

## 📈 Examples

### Basic Usage
```rust
use lightning_md::LightningMD;

let lmd = LightningMD::new();
let html = lmd.to_html("# Hello World").unwrap();
```

### Advanced Configuration
```rust
use lightning_md::{LightningMD, ParserOptions, SecurityMode};

let options = ParserOptions {
    math: true,
    security_mode: SecurityMode::Strict,
    tables: true,
    ..Default::default()
};

let lmd = LightningMD::with_options(options);
```

### Security Processing
```rust
let (html, report) = lmd.to_html_secure(untrusted_content).unwrap();
if report.total_violations > 0 {
    println!("⚠️ Security violations detected");
}
```

### Performance Optimization
```rust
// Parallel processing
let results = lmd.batch_process_parallel(documents).unwrap();

// Memory optimization  
let html = lmd.to_html_optimized(large_document).unwrap();

// Performance monitoring
let report = lmd.generate_memory_efficiency_report();
```

---

## ⚠️ Error Handling

All methods return `LMDResult<T>` which is an alias for `Result<T, LMDError>`.

**Error Types:**
- `ParseError` - Invalid Markdown syntax
- `RenderError` - Rendering failure
- `ProcessingError` - General processing error
- `SecurityError` - Security violation
- `ConfigError` - Invalid configuration
- `PluginError` - Plugin-related error
- `IoError` - File system error

```rust
match lmd.to_html(markdown) {
    Ok(html) => println!("Success: {}", html),
    Err(err) => match err {
        LMDError::ParseError(msg) => println!("Parse error: {}", msg),
        LMDError::SecurityError(msg) => println!("Security error: {}", msg),
        _ => println!("Other error: {}", err),
    }
}
```

---

## 🔗 Related

- [ParserOptions](./ParserOptions.md) - Configuration options
- [SecurityConfig](../security/SecurityConfig.md) - Security settings
- [Plugin Development](../plugins/development.md) - Creating plugins
- [Performance Guide](../performance/optimization.md) - Optimization tips