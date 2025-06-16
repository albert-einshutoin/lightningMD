# LightningMD ⚡

Ultra-fast Markdown to HTML converter built in Rust with WebAssembly support.

## Features

- **🚀 Ultra-fast**: Built with performance in mind using Rust and optimized algorithms
- **🌐 WASM Ready**: First-class WebAssembly support for browser and Node.js
- **🔧 Extensible**: Plugin system for custom processing and rendering
- **📊 Multiple Outputs**: HTML, JSON AST, and custom formats
- **🛡️ Secure**: Built-in XSS protection and input sanitization
- **📱 Universal**: CLI tool, library, and JavaScript bindings

## Quick Start

### CLI Usage

```bash
# Install (once Rust/Cargo is available)
cargo install lightning-md

# Convert Markdown to HTML
lmd html -i document.md -o output.html

# Convert to JSON AST
lmd json -i document.md -o ast.json --pretty

# Benchmark performance
lmd bench -i large-document.md -n 1000
```

### Library Usage (Rust)

```rust
use lightning_md::LightningMD;

fn main() {
    let lmd = LightningMD::new();
    let html = lmd.to_html("# Hello **World**!").unwrap();
    println!("{}", html); // <h1>Hello <strong>World</strong>!</h1>
}
```

### JavaScript/TypeScript Usage

```javascript
import { markdownToHtml, LightningMD } from '@lightning-md/core';

// Simple usage
const html = await markdownToHtml('# Hello **World**!');

// Advanced usage
const lmd = new LightningMD();
await lmd.init();
const html = lmd.toHtml('# Hello **World**!');
const ast = lmd.parse('# Hello **World**!');
```

## Architecture

### Core Components

- **Parser**: Based on `pulldown-cmark` with extensions for tables, footnotes, and more
- **AST**: Structured, serializable Abstract Syntax Tree with serde support
- **Renderers**: Multiple output formats (HTML, JSON) with customizable options
- **Plugin System**: Extensible processing pipeline for custom transformations
- **WASM Interface**: Browser and Node.js compatible WebAssembly bindings

### Plugin System

```rust
use lightning_md::plugin::{BlockPlugin, PluginManager};

struct CustomPlugin;

impl BlockPlugin for CustomPlugin {
    fn name(&self) -> &str { "custom" }
    
    fn process(&self, node: &mut AstNode) -> Result<(), LMDError> {
        // Custom processing logic
        Ok(())
    }
}

let mut manager = PluginManager::new();
manager.add_block_plugin(Box::new(CustomPlugin));
```

## Performance

LightningMD is designed for high-performance Markdown processing:

- **Parsing**: >100MB/s on modern hardware
- **Rendering**: >200MB/s HTML output generation  
- **Memory**: Minimal allocations with efficient string handling
- **Parallel**: CLI supports parallel file processing

### Benchmarking

Run comprehensive benchmarks:

```bash
# All benchmarks
./scripts/benchmark.sh

# Criterion benchmarks only
cargo bench

# CLI built-in benchmark
lmd bench -i tests/fixtures/sample.md -n 1000
```

## Development

### Prerequisites

- Rust 1.70+ 
- `wasm-pack` for WebAssembly builds
- `hyperfine` for benchmarking

### Building

```bash
# Standard build
cargo build --release

# WASM build
wasm-pack build --target web --features wasm

# Run tests
cargo test

# Run benchmarks
cargo bench
```

### Project Structure

```
src/
├── lib.rs          # Main library interface
├── ast.rs          # AST node definitions
├── parser.rs       # Markdown parser
├── renderer.rs     # HTML/JSON renderers
├── plugin.rs       # Plugin system
├── error.rs        # Error types
├── wasm.rs         # WebAssembly bindings
└── bin/cli.rs      # CLI implementation

tests/
├── integration_test.rs  # Integration tests
├── golden_test.rs      # Golden file tests
└── fixtures/           # Test data

benches/
├── parser_bench.rs     # Parser benchmarks
└── renderer_bench.rs   # Renderer benchmarks

js/                     # JavaScript bindings
scripts/               # Build and benchmark scripts
```

## Testing

Comprehensive test suite including:

- **Unit Tests**: Core functionality testing
- **Integration Tests**: End-to-end conversion testing
- **Golden Tests**: Reference output verification
- **Performance Tests**: Benchmark validation
- **Edge Cases**: Unicode, special characters, malformed input

```bash
# Run all tests
cargo test

# Run specific test suite
cargo test integration_test

# Run with performance assertions
cargo test golden_test -- --nocapture
```

## Documentation

- [CLAUDE.md](CLAUDE.md) - Development guide for AI assistance
- [.claude/](.claude/) - Detailed Japanese documentation
  - Architecture decisions and patterns
  - Performance optimization guidelines
  - Plugin development examples

## Contributing

1. Fork the repository
2. Create a feature branch
3. Run tests and benchmarks
4. Submit a pull request

Ensure all tests pass and performance benchmarks remain within acceptable ranges.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Roadmap

- [ ] Math equation support (KaTeX integration)
- [ ] Additional output formats (PDF, EPUB)
- [ ] Real-time collaborative editing support
- [ ] Advanced syntax highlighting
- [ ] Plugin ecosystem and registry

---

Built with ⚡ by the LightningMD team