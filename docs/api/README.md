# 📚 LightningMD API Documentation

**Ultra-fast Markdown to HTML converter with WebAssembly support**

---

## 🚀 Quick Start

```rust
use lightning_md::LightningMD;

// Create instance
let lmd = LightningMD::new();

// Convert Markdown to HTML
let html = lmd.to_html("# Hello World\n\nThis is **bold** text.").unwrap();
println!("{}", html);
// Output: <h1>Hello World</h1><p>This is <strong>bold</strong> text.</p>
```

## 📖 API Overview

### Core Classes

| Class | Description | Usage |
|-------|-------------|-------|
| [`LightningMD`](./core/LightningMD.md) | Main parser and renderer | Primary API for all operations |
| [`Parser`](./core/Parser.md) | Markdown parsing engine | Low-level parsing control |
| [`HtmlRenderer`](./core/HtmlRenderer.md) | HTML output renderer | Custom HTML generation |
| [`JsonRenderer`](./core/JsonRenderer.md) | JSON AST renderer | AST inspection and processing |

### Plugin System

| Component | Description | Usage |
|-----------|-------------|-------|
| [`PluginRegistry`](./plugins/PluginRegistry.md) | Plugin management | Register and configure plugins |
| [`LightningPlugin`](./plugins/LightningPlugin.md) | Plugin trait | Create custom plugins |
| [`Built-in Plugins`](./plugins/built-in.md) | Pre-built plugins | GFM, Math, Security features |

### Security Features

| Feature | Description | Usage |
|---------|-------------|-------|
| [`SecurityConfig`](./security/SecurityConfig.md) | Security settings | XSS prevention, URL validation |
| [`Sandbox`](./security/Sandbox.md) | Content sandboxing | Secure content processing |
| [`HtmlSanitizer`](./security/HtmlSanitizer.md) | HTML sanitization | Clean untrusted HTML |

### WASM Integration

| Component | Description | Usage |
|-----------|-------------|-------|
| [`WasmLightningMD`](./wasm/WasmLightningMD.md) | WASM main class | Browser/Node.js usage |
| [`WasmHtmlRenderer`](./wasm/WasmHtmlRenderer.md) | WASM HTML renderer | Client-side rendering |
| [`TypeScript Types`](./wasm/typescript.md) | Type definitions | TypeScript integration |

---

## 🔧 Configuration

### Parser Options

```rust
use lightning_md::{LightningMD, ParserOptions, SecurityMode};

let options = ParserOptions {
    // Enable GitHub Flavored Markdown
    tables: true,
    strikethrough: true,
    autolink: true,
    
    // Enable math support
    math: true,
    
    // Security settings
    security_mode: SecurityMode::Safe,
    escape_html: true,
    
    // Advanced features
    footnotes: true,
    smart_punctuation: true,
    
    ..Default::default()
};

let lmd = LightningMD::with_options(options);
```

### Preset Configurations

```rust
// Optimized for blog content
let blog_lmd = LightningMD::blog();

// Optimized for documentation
let docs_lmd = LightningMD::docs();

// GitHub-compatible settings
let github_lmd = LightningMD::github();
```

---

## 📝 Common Use Cases

### 1. Basic Markdown Processing

```rust
use lightning_md::LightningMD;

let lmd = LightningMD::new();

// Simple conversion
let html = lmd.to_html("**Bold** and *italic* text").unwrap();

// Get JSON AST
let json = lmd.to_json("# Heading").unwrap();

// Parse to AST object
let ast = lmd.parse("## Subheading").unwrap();
```

### 2. Math Support

```rust
use lightning_md::LightningMD;

let lmd = LightningMD::new();

let markdown = r#"
# Math Examples

Inline math: $E = mc^2$

Display math:
$$\int_0^1 x^2 dx = \frac{1}{3}$$
"#;

let html = lmd.to_html(markdown).unwrap();
// Contains: <span class="math inline">E = mc^2</span>
//          <div class="math display">\int_0^1 x^2 dx = \frac{1}{3}</div>
```

### 3. Security-First Processing

```rust
use lightning_md::{LightningMD, SecurityMode, SandboxConfig};

let lmd = LightningMD::new();

// Secure processing with report
let (html, report) = lmd.to_html_secure(
    "# Safe Content\n\n<script>alert('xss')</script>"
).unwrap();

// Custom sandbox
let sandbox_config = SandboxConfig::strict();
let (html, report) = lmd.to_html_with_sandbox(
    "Untrusted content", 
    sandbox_config
).unwrap();

println!("Blocked {} violations", report.total_violations);
```

### 4. Plugin System

```rust
use lightning_md::{LightningMD, PluginConfig};

let mut lmd = LightningMD::new();

// Register built-in plugins
let emoji_plugin = EmojiPlugin::new();
lmd.register_plugin(emoji_plugin).unwrap();

// Configure plugin
let config = PluginConfig {
    enabled: true,
    settings: HashMap::from([
        ("custom_emojis".to_string(), serde_json::json!({
            ":lightning:": "⚡"
        }))
    ]),
    priority: None,
};
lmd.configure_plugin("emoji_replacer", config).unwrap();

// Use with plugins
let html = lmd.to_html_with_plugins("Hello :lightning: world!").unwrap();
// Output: Hello ⚡ world!
```

### 5. Performance Optimization

```rust
use lightning_md::LightningMD;

let lmd = LightningMD::new();

// Memory-optimized processing
let html = lmd.to_html_optimized("Large content...").unwrap();

// Parallel batch processing
let contents = vec!["# Doc 1".to_string(), "# Doc 2".to_string()];
let results = lmd.batch_process_parallel(contents).unwrap();

// Get performance metrics
let stats = lmd.get_parallel_stats();
let memory_report = lmd.generate_memory_efficiency_report();
println!("{}", memory_report.format_report());
```

### 6. Document Analysis

```rust
use lightning_md::{LightningMD, AnalysisOptions};

let lmd = LightningMD::new();

let markdown = r#"
# Document Title

This document has multiple sections with [links](https://example.com)
and ![images](image.jpg).

## Section 1
Content with **formatting**.

## Section 2  
More content with `code` and math $x = 1$.
"#;

// Comprehensive analysis
let analysis = lmd.analyze_document(markdown).unwrap();

println!("Word count: {}", analysis.metrics.word_count);
println!("Reading time: {} minutes", analysis.metrics.reading_time_minutes);
println!("Headings: {}", analysis.structure.headings.len());
println!("Links: {}", analysis.extracted_content.links.len());
```

### 7. HTML to Markdown Conversion

```rust
use lightning_md::{LightningMD, ConversionOptions};

let lmd = LightningMD::new();

let html = r#"
<h1>Title</h1>
<p>This is <strong>bold</strong> text with a 
<a href="https://example.com">link</a>.</p>
"#;

// Basic conversion
let markdown = lmd.html_to_markdown(html).unwrap();

// With custom options
let options = ConversionOptions {
    preserve_whitespace: true,
    convert_relative_urls: true,
    base_url: Some("https://example.com".to_string()),
    ..Default::default()
};
let markdown = lmd.html_to_markdown_with_options(html, options).unwrap();
```

---

## 🌐 WASM Usage

### Browser Usage

```javascript
import init, { WasmLightningMD } from './lightning_md.js';

async function processMarkdown() {
    // Initialize WASM module
    await init();
    
    // Create instance
    const lmd = new WasmLightningMD();
    
    // Process markdown
    const html = lmd.toHtml("# Hello from WASM!");
    
    // Get JSON AST
    const json = lmd.toJson("**Bold text**");
    
    // Clean up
    lmd.free();
}
```

### Node.js Usage

```javascript
const { WasmLightningMD } = require('@lightning-md/core');

const lmd = new WasmLightningMD();

// Process with math support
const markdown = "Math: $E = mc^2$ and display: $$\\int x dx$$";
const html = lmd.toHtml(markdown);

console.log(html);
lmd.free();
```

### TypeScript Integration

```typescript
import { WasmLightningMD, ParserOptions } from '@lightning-md/core';

const options: ParserOptions = {
    math: true,
    security_mode: "Safe",
    tables: true
};

const lmd = WasmLightningMD.withOptions(options);
const html: string = lmd.toHtml("# TypeScript Example");
```

---

## 🔗 API Reference Links

### Core API
- [LightningMD Class](./core/LightningMD.md) - Main API
- [Parser Options](./core/ParserOptions.md) - Configuration
- [Error Handling](./core/errors.md) - Error types and handling

### Advanced Features  
- [Plugin Development](./plugins/development.md) - Create plugins
- [Security Configuration](./security/configuration.md) - Security setup
- [Performance Tuning](./performance/optimization.md) - Performance tips

### Integration Guides
- [WASM Integration](./wasm/integration.md) - Web/Node.js setup
- [CLI Usage](./cli/usage.md) - Command-line interface
- [Migration Guide](./migration/README.md) - From other parsers

---

## 🆘 Need Help?

- 📖 [Full Documentation](https://lightning-md.github.io/docs/)
- 🐛 [Issue Tracker](https://github.com/lightning-md/lightning-md/issues)
- 💬 [Discussions](https://github.com/lightning-md/lightning-md/discussions)
- 📧 [Email Support](mailto:support@lightning-md.org)

---

**⚡ LightningMD - Blazing fast, secure, and feature-rich Markdown processing**