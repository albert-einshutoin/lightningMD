# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

LightningMD is a high-performance Markdown to HTML converter built in Rust with WebAssembly support. The project aims for ultra-fast conversion, extensibility, WASM compatibility, and both CLI/browser support.

**Target Users**: Blog pipeline developers, documentation sites, VSCode extension integrators

## Development Commands

*Note: Commands will be established as the Rust project structure is implemented*

Expected commands:
- `cargo build` - Build the Rust core
- `cargo test` - Run unit tests  
- `cargo clippy` - Run linting
- `wasm-pack build --target web` - Build WASM module
- `wasm-pack test --node` - Run WASM tests

## Architecture

### Core Components
- **Parser**: Built on pulldown-cmark (comrak migration under consideration)
- **AST**: Structured nodes with serde serialization support
- **Renderer**: Multiple output formats (HTML, JSON, plain text)
- **Plugin System**: BlockPlugin/InlinePlugin traits for extensibility
- **WASM Interface**: Browser/Node.js compatibility via wasm-bindgen
- **CLI**: Command-line interface with parallel processing support

### Data Flow
Markdown Input → AST → HTML/AST JSON → Output/Cache → CLI/WASM

### Plugin Architecture
```rust
pub trait BlockPlugin {
    fn name(&self) -> &str;
    fn process(&self, node: &mut AstNode) -> Result<(), LMDError>;
}
```

## Code Style & Standards

### Rust
- Use `rustfmt` and `clippy` (deny level: clippy::all, clippy::pedantic)
- Error handling via `thiserror`/`anyhow` with structured `LMDError`
- Document functions with `///` and include doc-tests
- Module organization: separate AST definitions from parser logic

### WASM/JavaScript
- Export functions via `wasm-bindgen` with consistent naming
- ESM wrapper patterns with Promise handling
- Require `init()` call before WASM usage

### Security
- XSS prevention: proper HTML escaping for text nodes and attributes
- Input sanitization for plugin-generated HTML
- Regular dependency auditing with `cargo-audit`

## Testing Strategy

### Unit Tests
- Parser: Markdown fragments → AST structure validation
- Renderer: AST → HTML/JSON output verification  
- Plugins: Normal and edge case coverage

### Integration Tests
- Golden file testing with sample Markdown/HTML pairs
- Cross-platform compatibility (Linux/macOS/Windows)
- WASM environment testing

### Performance
- Benchmark with `hyperfine`
- Target thresholds with ±20% variance alerts
- Memory usage monitoring for parallel processing

## Documentation Structure

Detailed Japanese documentation exists in `.claude/` directory:
- `.claude/CLAUDE.md` - AI interaction guidelines and coding standards
- `.claude/context.md` - Business requirements and technical constraints  
- `.claude/project-knowledge.md` - Architecture decisions and design patterns
- `.claude/common-patterns.md` - Reusable code patterns
- `.claude/project-improvements.md` - Future enhancements and optimizations

Refer to these files for comprehensive project context and implementation details.