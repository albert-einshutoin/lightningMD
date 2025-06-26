# 🚀 Quick Start Guide

Get up and running with LightningMD in under 5 minutes!

---

## 📦 Installation

### Rust/Cargo

Add to your `Cargo.toml`:

```toml
[dependencies]
lightning-md = "0.1"
```

### JavaScript/Node.js

```bash
npm install @lightning-md/core
```

### CLI Tool

```bash
cargo install lightning-md
```

---

## 🏃‍♂️ Basic Usage

### Rust

```rust
use lightning_md::LightningMD;

fn main() {
    // Create instance
    let lmd = LightningMD::new();
    
    // Convert Markdown to HTML
    let markdown = r#"
# Hello LightningMD! ⚡

This is **bold** and *italic* text.

## Features

- Ultra-fast parsing
- Math support: $E = mc^2$
- Security built-in
- WASM ready

```rust
let code = "println!(\"Hello, World!\");";
```

> LightningMD is blazing fast!

| Feature | Status |
|---------|--------|
| Speed | ✅ |
| Security | ✅ |
| Math | ✅ |
"#;

    let html = lmd.to_html(markdown).unwrap();
    println!("{}", html);
}
```

### JavaScript/Browser

```html
<!DOCTYPE html>
<html>
<head>
    <title>LightningMD Example</title>
    <script type="module">
        import init, { WasmLightningMD } from './lightning_md.js';
        
        async function main() {
            // Initialize WASM
            await init();
            
            // Create instance
            const lmd = new WasmLightningMD();
            
            // Process markdown
            const markdown = "# Hello from WASM!\n\nMath: $x^2 + y^2 = z^2$";
            const html = lmd.toHtml(markdown);
            
            // Display result
            document.getElementById('output').innerHTML = html;
            
            // Clean up
            lmd.free();
        }
        
        main();
    </script>
</head>
<body>
    <div id="output"></div>
</body>
</html>
```

### Node.js

```javascript
const { WasmLightningMD } = require('@lightning-md/core');

// Create instance
const lmd = new WasmLightningMD();

// Process markdown
const markdown = `
# Node.js Example

This works in **Node.js** too!

Math: $\\sum_{i=1}^{n} i = \\frac{n(n+1)}{2}$
`;

const html = lmd.toHtml(markdown);
console.log(html);

// Clean up
lmd.free();
```

### TypeScript

```typescript
import { WasmLightningMD, ParserOptions } from '@lightning-md/core';

// Type-safe configuration
const options: ParserOptions = {
    math: true,
    tables: true,
    security_mode: "Safe"
};

const lmd = WasmLightningMD.withOptions(options);
const html: string = lmd.toHtml("# TypeScript Example");

console.log(html);
lmd.free();
```

### CLI

```bash
# Convert file
lmd convert input.md output.html

# Pipe input
echo "# Hello CLI" | lmd convert --output html

# With options
lmd convert input.md --math --security strict --format html

# Batch processing
lmd batch docs/*.md --output-dir dist/

# Analysis
lmd analyze document.md --metrics --structure --performance
```

---

## ⚡ Key Features Examples

### 1. Math Support (LaTeX)

```rust
let lmd = LightningMD::new();

let math_content = r#"
# Mathematical Expressions

Inline math: $E = mc^2$ and $x = \frac{-b \pm \sqrt{b^2-4ac}}{2a}$

Display math:
$$
\begin{aligned}
\nabla \times \vec{\mathbf{B}} -\, \frac1c\, \frac{\partial\vec{\mathbf{E}}}{\partial t} &= \frac{4\pi}{c}\vec{\mathbf{j}} \\
\nabla \cdot \vec{\mathbf{E}} &= 4 \pi \rho \\
\nabla \times \vec{\mathbf{E}}\, +\, \frac1c\, \frac{\partial\vec{\mathbf{B}}}{\partial t} &= \vec{\mathbf{0}} \\
\nabla \cdot \vec{\mathbf{B}} &= 0
\end{aligned}
$$
"#;

let html = lmd.to_html(math_content).unwrap();
// Contains: <span class="math inline">...</span> and <div class="math display">...</div>
```

### 2. Security-First Processing

```rust
use lightning_md::{LightningMD, SecurityMode};

let lmd = LightningMD::new();

// Potentially dangerous content
let unsafe_content = r#"
# User Content

<script>alert('XSS attempt!');</script>

[Suspicious link](javascript:alert('click'))

<img src="x" onerror="alert('img xss')">
"#;

// Secure processing with report
let (safe_html, security_report) = lmd.to_html_secure(unsafe_content).unwrap();

println!("Blocked {} violations:", security_report.total_violations);
for (violation_type, count) in &security_report.violations_by_type {
    println!("  {}: {}", violation_type, count);
}

// Output is safe to display
println!("Safe HTML: {}", safe_html);
```

### 3. High-Performance Batch Processing

```rust
use lightning_md::LightningMD;

let lmd = LightningMD::new();

// Large batch of documents
let documents = vec![
    "# Document 1\n\nContent...".to_string(),
    "# Document 2\n\nMore content...".to_string(),
    // ... thousands more
];

// Parallel processing
let start = std::time::Instant::now();
let result = lmd.batch_process_parallel(documents).unwrap();
let duration = start.elapsed();

println!("Processed {} documents in {:?}", result.results.len(), duration);
println!("Throughput: {:.1} docs/sec", result.stats.throughput);
println!("Success rate: {:.1}%", 
    result.results.iter().filter(|r| r.success).count() as f64 / 
    result.results.len() as f64 * 100.0
);

// Memory efficiency report
let memory_report = lmd.generate_memory_efficiency_report();
println!("{}", memory_report.format_report());
```

### 4. Document Analysis

```rust
let lmd = LightningMD::new();

let document = r#"
# Research Paper: Quantum Computing

## Abstract
This paper explores quantum computing principles...

## Introduction
Quantum computing represents a paradigm shift...

### Key Concepts
1. **Superposition**: Quantum bits can exist in multiple states
2. **Entanglement**: Quantum particles become correlated
3. **Interference**: Quantum states can interfere with each other

## Mathematical Framework

The quantum state can be represented as:
$$|\psi\rangle = \alpha|0\rangle + \beta|1\rangle$$

Where $|\alpha|^2 + |\beta|^2 = 1$.

## References
1. [Nielsen & Chuang](https://quantum.info)
2. [Quantum Computing: An Applied Approach](https://link.to.book)

![Quantum Circuit](quantum-circuit.png "Quantum Circuit Diagram")
"#;

let analysis = lmd.analyze_document(document).unwrap();

// Document metrics
println!("📊 Document Metrics:");
println!("  Words: {}", analysis.metrics.word_count);
println!("  Characters: {}", analysis.metrics.character_count);
println!("  Reading time: {} minutes", analysis.metrics.reading_time_minutes);
println!("  Complexity score: {:.2}", analysis.metrics.complexity_score);

// Structure analysis
println!("\n🏗️ Document Structure:");
println!("  Headings: {}", analysis.structure.headings.len());
println!("  Max depth: {}", analysis.structure.depth_analysis.max_heading_depth);
println!("  Sections: {}", analysis.structure.sections.len());

// Content extraction
println!("\n📝 Extracted Content:");
println!("  Links: {}", analysis.extracted_content.links.len());
println!("  Images: {}", analysis.extracted_content.images.len());
println!("  Code blocks: {}", analysis.extracted_content.code_blocks.len());

// SEO insights
println!("\n🔍 SEO Analysis:");
println!("  Has title: {}", analysis.insights.seo_analysis.has_title);
println!("  Heading structure score: {:.2}", 
    analysis.insights.seo_analysis.heading_structure_score);
```

### 5. Plugin System

```rust
use lightning_md::{LightningMD, PluginConfig};
use std::collections::HashMap;

let mut lmd = LightningMD::new();

// Register emoji plugin
let emoji_plugin = EmojiPlugin::new();
lmd.register_plugin(emoji_plugin).unwrap();

// Configure with custom emojis
let config = PluginConfig {
    enabled: true,
    settings: HashMap::from([
        ("custom_mappings".to_string(), serde_json::json!({
            ":lightning:": "⚡",
            ":rocket:": "🚀",
            ":fire:": "🔥"
        }))
    ]),
    priority: None,
};

lmd.configure_plugin("emoji_replacer", config).unwrap();

// Process with plugins
let content = "LightningMD is :lightning: fast, :rocket: powered, and :fire: hot!";
let html = lmd.to_html_with_plugins(content).unwrap();
// Output: "LightningMD is ⚡ fast, 🚀 powered, and 🔥 hot!"

// Plugin report
let report = lmd.get_plugin_report();
println!("{}", report.format_report());
```

---

## 🎯 Common Patterns

### 1. Configuration Presets

```rust
// Blog content
let blog_lmd = LightningMD::blog();

// Documentation
let docs_lmd = LightningMD::docs();

// GitHub compatibility
let github_lmd = LightningMD::github();

// Custom configuration
use lightning_md::{ParserOptions, SecurityMode};

let custom_lmd = LightningMD::with_options(ParserOptions {
    math: true,
    security_mode: SecurityMode::Strict,
    footnotes: true,
    smart_punctuation: true,
    highlight: true,
    ..Default::default()
});
```

### 2. Error Handling

```rust
use lightning_md::{LightningMD, LMDError};

let lmd = LightningMD::new();

match lmd.to_html(markdown_content) {
    Ok(html) => {
        println!("Success: {}", html);
    }
    Err(LMDError::ParseError(msg)) => {
        eprintln!("Parse error: {}", msg);
    }
    Err(LMDError::SecurityError(msg)) => {
        eprintln!("Security error: {}", msg);
    }
    Err(err) => {
        eprintln!("Other error: {}", err);
    }
}
```

### 3. Performance Monitoring

```rust
let lmd = LightningMD::new();

// Process with timing
let start = std::time::Instant::now();
let html = lmd.to_html_optimized(large_content).unwrap();
let duration = start.elapsed();

// Get performance metrics
let memory_stats = lmd.get_memory_stats();
let parallel_stats = lmd.get_parallel_stats();

println!("Processing time: {:?}", duration);
println!("Memory efficiency: {:.1}%", memory_stats.overall_hit_rate() * 100.0);
println!("Parallel efficiency: {:.1}%", parallel_stats.efficiency * 100.0);
```

---

## 🔧 Configuration Tips

### Security Levels

```rust
use lightning_md::{ParserOptions, SecurityMode};

// Maximum security (enterprise)
let strict_options = ParserOptions {
    security_mode: SecurityMode::Strict,
    html: false,
    escape_html: true,
    ..Default::default()
};

// Balanced security (recommended)
let safe_options = ParserOptions {
    security_mode: SecurityMode::Safe,
    html: true,
    escape_html: true,
    ..Default::default()
};

// Trusted content
let trusted_options = ParserOptions {
    security_mode: SecurityMode::Trusted,
    ..Default::default()
};
```

### Performance Tuning

```rust
// Memory optimization
lmd.clear_memory_pools(); // Free memory when needed

// Parallel processing
let optimal_workers = num_cpus::get();
let result = lmd.process_parallel_with_workers(contents, optimal_workers).unwrap();

// SIMD optimization (automatic when available)
let html = lmd.to_html_optimized(content).unwrap();
```

---

## 🆘 Next Steps

1. **📖 Read the [Full API Documentation](../api/README.md)**
2. **🔌 Learn [Plugin Development](../plugins/development.md)**
3. **🛡️ Configure [Security Settings](../security/configuration.md)**
4. **⚡ Optimize [Performance](../performance/optimization.md)**
5. **🌐 Integrate [WASM](../wasm/integration.md)**

---

## 💡 Tips

- **Start with presets** (`blog()`, `docs()`, `github()`) for common use cases
- **Use `to_html()`** for best performance, `to_html_with_ast()` for plugins
- **Enable security** by default, especially for user-generated content
- **Monitor performance** with built-in metrics and reports
- **Leverage parallel processing** for batch operations
- **Configure plugins** to extend functionality as needed

---

**⚡ You're now ready to build lightning-fast Markdown applications!**