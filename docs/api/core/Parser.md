# Parser Class

**Core Markdown parsing engine for LightningMD**

```rust
pub struct Parser {
    options: Options,
}
```

The `Parser` struct is the core parsing engine that converts raw Markdown text into structured AST (Abstract Syntax Tree) nodes. Built on top of `pulldown-cmark`, it provides comprehensive CommonMark compliance with GitHub Flavored Markdown extensions, math support, and robust error handling.

---

## 🏗️ Constructors

### `new() -> Self`

Creates a new parser with default options optimized for common use cases.

```rust
use lightning_md::Parser;

let parser = Parser::new();
```

**Default Features Enabled:**
- ✅ Tables (GitHub-style)
- ✅ Footnotes
- ✅ Strikethrough text
- ✅ Task lists with checkboxes
- ✅ Smart punctuation (quotes, dashes)
- ✅ Math expressions ($...$, $$...$$)

**Performance:** Optimized for ~95% of common Markdown documents.

### `with_options(options: Options) -> Self`

Creates a parser with custom pulldown-cmark options for fine-grained control.

```rust
use lightning_md::Parser;
use pulldown_cmark::Options;

let mut options = Options::empty();
options.insert(Options::ENABLE_TABLES);
options.insert(Options::ENABLE_MATH);

let parser = Parser::with_options(options);
```

**Available Options:**
- `ENABLE_TABLES` - GitHub-style tables
- `ENABLE_FOOTNOTES` - Reference-style footnotes
- `ENABLE_STRIKETHROUGH` - ~~strikethrough~~ text
- `ENABLE_TASKLISTS` - - [x] Task list items
- `ENABLE_SMART_PUNCTUATION` - "Smart quotes" and em-dashes
- `ENABLE_MATH` - LaTeX math expressions
- `ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS` - YAML frontmatter
- `ENABLE_YAML_STYLE_METADATA_BLOCKS` - Alternative frontmatter

---

## 📝 Core Parsing Methods

### `parse(&self, markdown: &str) -> LMDResult<AstNode>`

Parses Markdown text into a structured AST representation.

```rust
use lightning_md::{Parser, AstNode};

let parser = Parser::new();
let ast = parser.parse(r#"
# Hello World

This is a **bold** statement with *emphasis*.

- List item 1
- List item 2

```rust
fn main() {
    println!("Hello!");
}
```
"#).unwrap();

// The root is always a Document node
if let AstNode::Document { children } = ast {
    println!("Document contains {} top-level elements", children.len());
    
    for child in children {
        match child {
            AstNode::Heading { level, .. } => {
                println!("Found heading level {}", level);
            }
            AstNode::List { ordered, .. } => {
                println!("Found {} list", if ordered { "ordered" } else { "unordered" });
            }
            AstNode::CodeBlock { language, .. } => {
                println!("Found code block: {:?}", language);
            }
            _ => {}
        }
    }
}
```

**AST Node Types:**

**Block Elements:**
- `Document { children }` - Root container
- `Heading { level, children }` - H1-H6 headings
- `Paragraph { children }` - Text paragraphs
- `CodeBlock { language, content }` - Fenced/indented code
- `List { ordered, tight, start, children }` - Ordered/unordered lists
- `ListItem { children }` - Individual list items
- `BlockQuote { children }` - > blockquotes
- `Table { alignments, children }` - Tables with alignment
- `TableHead/TableRow/TableCell { children }` - Table structure
- `HtmlBlock { content }` - Block-level HTML
- `FootnoteDefinition { name, children }` - Footnote definitions

**Inline Elements:**
- `Text { content }` - Plain text content
- `Strong { children }` - **bold** text
- `Emphasis { children }` - *italic* text
- `Code { content }` - `inline code`
- `Link { url, title, children }` - [links](url)
- `Image { url, alt, title }` - ![images](url)
- `Strikethrough { children }` - ~~strikethrough~~
- `HtmlInline { content }` - Inline HTML
- `FootnoteReference { name }` - Footnote references
- `InlineMath { content }` - $LaTeX$ math
- `DisplayMath { content }` - $$LaTeX$$ display math

**Special Elements:**
- `ThematicBreak` - Horizontal rules (---)
- `LineBreak` - Hard line breaks
- `SoftBreak` - Soft line breaks
- `TaskListMarker { checked }` - [x] checkboxes

**Performance:** Single-pass parsing with event-driven processing for optimal memory usage.

---

## ⚙️ Configuration Methods

### `options(&self) -> Options`

Returns the current parser options.

```rust
let parser = Parser::new();
let options = parser.options();

// Check if specific features are enabled
if options.contains(Options::ENABLE_TABLES) {
    println!("Tables are enabled");
}

if options.contains(Options::ENABLE_MATH) {
    println!("Math expressions are enabled");
}
```

**Use cases:**
- Debugging configuration issues
- Runtime feature detection
- Plugin compatibility checks

---

## 🔍 Event-Based Parsing

The parser uses pulldown-cmark's event-driven architecture internally, providing efficient streaming parsing without building intermediate representations.

### Internal Event Processing

```rust
// Internal event flow (for reference):
// Text: "**bold**" → Events: [Start(Strong), Text("bold"), End(Strong)]
// Text: "[link](url)" → Events: [Start(Link), Text("link"), End(Link)]
// Text: "# Title" → Events: [Start(Heading), Text("Title"), End(Heading)]
```

**Event Types Handled:**
- `Start(tag)` / `End(tag)` - Container elements
- `Text(content)` - Text content
- `Code(content)` - Inline code
- `Html(content)` - Raw HTML
- `Rule` - Horizontal rules
- `SoftBreak` / `HardBreak` - Line breaks
- `FootnoteReference` - Footnote markers
- `TaskListMarker` - Checkbox states
- `InlineMath` / `DisplayMath` - LaTeX expressions

**Benefits:**
- ✅ Memory efficient streaming
- ✅ Incremental processing
- ✅ Robust error recovery
- ✅ Consistent state management

---

## 🎯 Advanced Parsing Features

### Math Expression Support

The parser handles LaTeX-style math expressions with proper escaping and validation.

```rust
let parser = Parser::new();
let ast = parser.parse(r#"
Inline math: $E = mc^2$

Display math:
$$
\int_{-\infty}^{\infty} e^{-x^2} dx = \sqrt{\pi}
$$
"#).unwrap();

// Extract math expressions
fn extract_math(node: &AstNode) -> Vec<String> {
    let mut math_expressions = Vec::new();
    
    match node {
        AstNode::InlineMath { content } => {
            math_expressions.push(format!("Inline: {}", content));
        }
        AstNode::DisplayMath { content } => {
            math_expressions.push(format!("Display: {}", content));
        }
        _ => {
            if let Some(children) = node.children() {
                for child in children {
                    math_expressions.extend(extract_math(child));
                }
            }
        }
    }
    
    math_expressions
}
```

### Table Parsing with Alignment

Tables are parsed with column alignment information preserved.

```rust
let table_markdown = r#"
| Left | Center | Right |
|:-----|:------:|------:|
| L1   | C1     | R1    |
| L2   | C2     | R2    |
"#;

let ast = parser.parse(table_markdown).unwrap();

// Extract table information
if let AstNode::Document { children } = &ast {
    for child in children {
        if let AstNode::Table { alignments, children: table_children } = child {
            println!("Table with {} columns", alignments.len());
            for (i, alignment) in alignments.iter().enumerate() {
                println!("Column {}: {:?}", i + 1, alignment);
            }
        }
    }
}
```

**Table Alignment Types:**
- `TableAlignment::None` - No specific alignment
- `TableAlignment::Left` - Left-aligned (:---)
- `TableAlignment::Center` - Center-aligned (:---:)
- `TableAlignment::Right` - Right-aligned (---:)

### Task List Processing

Task lists are parsed with checkbox state tracking.

```rust
let task_list = r#"
- [x] Completed task
- [ ] Incomplete task
- [X] Also completed (case insensitive)
- Regular list item
"#;

let ast = parser.parse(task_list).unwrap();

// Extract task states
fn extract_tasks(node: &AstNode) -> Vec<(String, bool)> {
    let mut tasks = Vec::new();
    
    match node {
        AstNode::TaskListMarker { checked } => {
            // Task marker is followed by text content
            tasks.push((String::new(), *checked)); // Text filled by parent processing
        }
        AstNode::ListItem { children } => {
            let mut task_text = String::new();
            let mut is_task = false;
            let mut checked = false;
            
            for child in children {
                match child {
                    AstNode::TaskListMarker { checked: c } => {
                        is_task = true;
                        checked = *c;
                    }
                    AstNode::Text { content } => {
                        task_text.push_str(content);
                    }
                    _ => {}
                }
            }
            
            if is_task {
                tasks.push((task_text.trim().to_string(), checked));
            }
        }
        _ => {
            if let Some(children) = node.children() {
                for child in children {
                    tasks.extend(extract_tasks(child));
                }
            }
        }
    }
    
    tasks
}
```

---

## 🛡️ Error Handling & Recovery

### Robust Parse Error Recovery

The parser includes comprehensive error handling with detailed diagnostic information.

```rust
use lightning_md::{Parser, LMDError};

let parser = Parser::new();

// Parse potentially malformed content
let markdown = "# Heading\n\n**unclosed bold";

match parser.parse(markdown) {
    Ok(ast) => {
        println!("Parsed successfully");
        // Even with unclosed elements, parsing succeeds with recovery
    }
    Err(LMDError::ParseError { line, column, message }) => {
        println!("Parse error at {}:{}: {}", line, column, message);
    }
    Err(e) => {
        println!("Other error: {}", e);
    }
}
```

**Error Recovery Features:**
- ✅ Unclosed container recovery
- ✅ Invalid HTML handling
- ✅ Malformed link recovery
- ✅ Table structure validation
- ✅ Math expression validation

### Parse Warnings

The parser logs warnings for potentially problematic content without failing.

```rust
// Content that generates warnings but parses successfully
let problematic_content = r#"
# Heading

**Bold text that spans
multiple lines without proper closing**

[Link with spaces in URL](http://example.com/path with spaces)

| Table | With |
| Mismatched | Columns | Here |
"#;

let ast = parser.parse(problematic_content).unwrap();
// Check stderr for warning messages about:
// - Unclosed elements (automatically closed at document end)
// - Invalid URLs (preserved as-is with warning)
// - Table column mismatches (extra columns ignored)
```

---

## ⚡ Performance Characteristics

### Memory Usage

The parser uses a streaming approach with minimal memory overhead.

```rust
use lightning_md::Parser;
use std::time::Instant;

let parser = Parser::new();

// Large document processing
let large_markdown = std::fs::read_to_string("large_document.md").unwrap();

let start = Instant::now();
let ast = parser.parse(&large_markdown).unwrap();
let duration = start.elapsed();

println!("Parsed {} bytes in {:?}", large_markdown.len(), duration);
println!("Memory usage: Stack-based with O(depth) complexity");
```

**Performance Metrics:**
- **Speed:** ~50-100 MB/s parsing throughput
- **Memory:** O(nesting depth) stack usage
- **Scalability:** Linear time complexity O(n)
- **Allocation:** Minimal intermediate allocations

### Optimization Tips

```rust
// For maximum performance:
let mut options = Options::empty();
// Only enable needed features
options.insert(Options::ENABLE_TABLES);
// Skip expensive features if not needed
// options.insert(Options::ENABLE_MATH); // Skip if no math

let parser = Parser::with_options(options);

// Reuse parser instances
let documents = vec!["doc1.md", "doc2.md", "doc3.md"];
for doc_path in documents {
    let content = std::fs::read_to_string(doc_path).unwrap();
    let ast = parser.parse(&content).unwrap();
    process_ast(ast);
}
```

---

## 🔗 AST Navigation & Manipulation

### Tree Traversal Utilities

```rust
use lightning_md::{Parser, AstNode};

impl AstNode {
    // Helper method to recursively visit all nodes
    pub fn visit<F>(&self, mut visitor: F) 
    where 
        F: FnMut(&AstNode)
    {
        visitor(self);
        if let Some(children) = self.children() {
            for child in children {
                child.visit(&mut visitor);
            }
        }
    }
    
    // Helper to find specific node types
    pub fn find_nodes<P>(&self, predicate: P) -> Vec<&AstNode>
    where
        P: Fn(&AstNode) -> bool + Copy
    {
        let mut results = Vec::new();
        self.visit(|node| {
            if predicate(node) {
                results.push(node);
            }
        });
        results
    }
}

// Usage examples
let parser = Parser::new();
let ast = parser.parse("# Title\n\nSome **bold** text with [link](url)").unwrap();

// Find all headings
let headings = ast.find_nodes(|node| matches!(node, AstNode::Heading { .. }));
println!("Found {} headings", headings.len());

// Find all links
let links = ast.find_nodes(|node| matches!(node, AstNode::Link { .. }));
for link in links {
    if let AstNode::Link { url, title, .. } = link {
        println!("Link: {} (title: {:?})", url, title);
    }
}

// Extract all text content
let mut text_content = String::new();
ast.visit(|node| {
    if let AstNode::Text { content } = node {
        text_content.push_str(content);
        text_content.push(' ');
    }
});
println!("Text content: {}", text_content.trim());
```

### AST Serialization

All AST nodes implement Serde traits for serialization.

```rust
use lightning_md::Parser;
use serde_json;

let parser = Parser::new();
let ast = parser.parse("# Hello\n\n**World**").unwrap();

// Serialize to JSON
let json = serde_json::to_string_pretty(&ast).unwrap();
println!("AST as JSON:\n{}", json);

// Deserialize from JSON
let deserialized_ast: AstNode = serde_json::from_str(&json).unwrap();
assert_eq!(ast, deserialized_ast);
```

---

## 🧪 Testing & Validation

### CommonMark Compliance Testing

```rust
use lightning_md::Parser;

let parser = Parser::new();

// Test CommonMark examples
let commonmark_examples = vec![
    ("# ATX heading", "Heading"),
    ("**bold**", "Strong emphasis"),
    ("*italic*", "Emphasis"),
    ("[link](url)", "Link"),
    ("![image](url)", "Image"),
    ("> blockquote", "Blockquote"),
];

for (markdown, description) in commonmark_examples {
    match parser.parse(markdown) {
        Ok(ast) => println!("✅ {}: Parsed successfully", description),
        Err(e) => println!("❌ {}: Failed - {}", description, e),
    }
}
```

### Custom Validation

```rust
// Validate document structure
fn validate_document_structure(ast: &AstNode) -> Result<(), String> {
    match ast {
        AstNode::Document { children } => {
            if children.is_empty() {
                return Err("Document is empty".to_string());
            }
            
            // Check for proper heading hierarchy
            let mut last_heading_level = 0;
            for child in children {
                if let AstNode::Heading { level, .. } = child {
                    if *level > last_heading_level + 1 {
                        return Err(format!(
                            "Heading level {} follows level {} (skipped levels)", 
                            level, last_heading_level
                        ));
                    }
                    last_heading_level = *level;
                }
            }
            
            Ok(())
        }
        _ => Err("Root node must be Document".to_string()),
    }
}

let ast = parser.parse("# Title\n\n### Subsection").unwrap();
match validate_document_structure(&ast) {
    Ok(()) => println!("Document structure is valid"),
    Err(e) => println!("Structure warning: {}", e),
}
```

---

## 📊 Usage Examples

### Basic Document Processing

```rust
use lightning_md::Parser;

let parser = Parser::new();
let markdown = std::fs::read_to_string("document.md").unwrap();

match parser.parse(&markdown) {
    Ok(ast) => {
        println!("Document parsed successfully");
        
        // Process the AST
        process_document(&ast);
    }
    Err(e) => {
        eprintln!("Failed to parse document: {}", e);
        std::process::exit(1);
    }
}

fn process_document(ast: &AstNode) {
    // Your document processing logic here
    println!("Processing AST with {} nodes", count_nodes(ast));
}

fn count_nodes(node: &AstNode) -> usize {
    let mut count = 1;
    if let Some(children) = node.children() {
        for child in children {
            count += count_nodes(child);
        }
    }
    count
}
```

### Content Analysis

```rust
use lightning_md::{Parser, AstNode};
use std::collections::HashMap;

#[derive(Debug, Default)]
struct DocumentStats {
    word_count: usize,
    heading_count: HashMap<u8, usize>,
    link_count: usize,
    code_block_count: usize,
    image_count: usize,
    math_expression_count: usize,
}

impl DocumentStats {
    fn analyze(ast: &AstNode) -> Self {
        let mut stats = DocumentStats::default();
        Self::analyze_recursive(ast, &mut stats);
        stats
    }
    
    fn analyze_recursive(node: &AstNode, stats: &mut DocumentStats) {
        match node {
            AstNode::Text { content } => {
                stats.word_count += content.split_whitespace().count();
            }
            AstNode::Heading { level, .. } => {
                *stats.heading_count.entry(*level).or_insert(0) += 1;
            }
            AstNode::Link { .. } => {
                stats.link_count += 1;
            }
            AstNode::CodeBlock { .. } => {
                stats.code_block_count += 1;
            }
            AstNode::Image { .. } => {
                stats.image_count += 1;
            }
            AstNode::InlineMath { .. } | AstNode::DisplayMath { .. } => {
                stats.math_expression_count += 1;
            }
            _ => {}
        }
        
        if let Some(children) = node.children() {
            for child in children {
                Self::analyze_recursive(child, stats);
            }
        }
    }
}

// Usage
let parser = Parser::new();
let ast = parser.parse(&markdown_content).unwrap();
let stats = DocumentStats::analyze(&ast);

println!("Document Statistics:");
println!("  Words: {}", stats.word_count);
println!("  Headings: {:?}", stats.heading_count);
println!("  Links: {}", stats.link_count);
println!("  Code blocks: {}", stats.code_block_count);
println!("  Images: {}", stats.image_count);
println!("  Math expressions: {}", stats.math_expression_count);
```

### Batch Processing

```rust
use lightning_md::Parser;
use std::fs;
use std::path::Path;

fn process_markdown_files(directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let parser = Parser::new();
    
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.extension().map_or(false, |ext| ext == "md") {
            println!("Processing: {}", path.display());
            
            let content = fs::read_to_string(&path)?;
            match parser.parse(&content) {
                Ok(ast) => {
                    println!("  ✅ Parsed successfully");
                    
                    // Process each document
                    let output_path = path.with_extension("json");
                    let json = serde_json::to_string_pretty(&ast)?;
                    fs::write(output_path, json)?;
                }
                Err(e) => {
                    eprintln!("  ❌ Parse error: {}", e);
                }
            }
        }
    }
    
    Ok(())
}

// Usage
process_markdown_files(Path::new("./markdown_files")).unwrap();
```

---

## ⚠️ Error Handling

The parser returns `LMDResult<AstNode>` which provides detailed error information.

**Error Types:**
- `LMDError::ParseError { line, column, message }` - Parsing failures
- `LMDError::ConfigError { message }` - Invalid configuration
- `LMDError::IoError` - File system errors

```rust
use lightning_md::{Parser, LMDError};

let parser = Parser::new();

match parser.parse(markdown_content) {
    Ok(ast) => {
        // Process successful parse
        process_ast(ast);
    }
    Err(LMDError::ParseError { line, column, message }) => {
        eprintln!("Parse error at line {}, column {}: {}", line, column, message);
    }
    Err(LMDError::ConfigError { message }) => {
        eprintln!("Configuration error: {}", message);
    }
    Err(e) => {
        eprintln!("Unexpected error: {}", e);
    }
}
```

---

## 🔗 Related Documentation

- [AstNode](./AstNode.md) - AST node structure and types
- [LightningMD](./LightningMD.md) - High-level API using Parser
- [Renderer](./Renderer.md) - Converting AST to output formats
- [Performance Guide](../performance/parsing.md) - Optimization strategies
- [CommonMark Compliance](../compliance/commonmark.md) - Specification details